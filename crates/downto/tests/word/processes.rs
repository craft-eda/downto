//! Generated processes without an edge and a model of their executions (WS-5,
//! WS-6, WS-8).
//!
//! The model executes the statements one by one, as LRM 10.5, 10.6 and 10.8
//! have it, on values: it knows of no expression that stands for a path. Each
//! expression of the process stands once more as a concurrent assignment in a
//! block in which the variables are signals. Its value for the values that the
//! variables have at that point is that of the item of this assignment.
use super::{
    COLORS, Eval, HEADER, INPUTS, Reused, Ty, V, check_report, expression, from_value, literal, number,
    scalars,
};
use super::common::{mutate::Rng, pool};
use downto::api::{ElabRequest, Severity, WordLimits, WordReport};
use downto::design::{self, ExprId, ObjectId, ObjectKind, Value};
use downto::dump;
use downto::word::{Driven, ExprKind, Item, ItemKind, Outcome, Reason};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

/// The elements of a type.
#[derive(Clone)]
enum Form {
    Scalar(Ty),
    Array {
        /// The index values from the left.
        labels: Vec<i64>,
        element: Box<Form>,
        /// The type mark for a slice, if the test makes them.
        mark: Option<&'static str>,
    },
    /// The type `pair`.
    Pair,
}

fn vector(labels: Vec<i64>, of: Ty, mark: Option<&'static str>) -> Form {
    let element = Box::new(Form::Scalar(of));
    Form::Array { labels, element, mark }
}

fn form(ty: Ty, mark: &str) -> Form {
    let down = |l: i64, r: i64| (r..=l).rev().collect::<Vec<i64>>();
    // The bounds are the last part of a mark.
    let bounds = || {
        let list = mark.split_once('(').unwrap().1.trim_end_matches(')');
        match list.split_once(" downto ") {
            Some((l, r)) => down(l.parse().unwrap(), r.parse().unwrap()),
            None => {
                let (l, r) = list.split_once(" to ").unwrap();
                (l.parse().unwrap()..=r.parse().unwrap()).collect()
            }
        }
    };
    match ty {
        Ty::Vector => vector(bounds(), Ty::Logic, Some("std_logic_vector")),
        Ty::Unsigned => vector(bounds(), Ty::Logic, Some("unsigned")),
        Ty::Signed => vector(bounds(), Ty::Logic, Some("signed")),
        Ty::Bits => vector(bounds(), Ty::Bit, Some("bit_vector")),
        Ty::Low => vector(bounds(), Ty::Logic, Some("low")),
        Ty::Colors => vector(vec![0, 1, 2, 3], Ty::Logic, None),
        Ty::Rows => Form::Array {
            labels: vec![-1, 0],
            element: Box::new(vector(vec![1, 0], Ty::Logic, None)),
            mark: None,
        },
        _ => Form::Scalar(ty),
    }
}

impl Form {
    /// The element at the place `i`.
    fn element(&self, i: usize) -> Form {
        match self {
            Form::Array { element, .. } => (**element).clone(),
            Form::Pair if i == 0 => Form::Scalar(Ty::Bit),
            Form::Pair => vector(vec![0, 1], Ty::Logic, None),
            Form::Scalar(_) => panic!("a scalar has no elements"),
        }
    }

    fn len(&self) -> usize {
        match self {
            Form::Array { labels, .. } => labels.len(),
            Form::Pair => 2,
            Form::Scalar(_) => 0,
        }
    }

    /// How many scalars it has.
    fn count(&self) -> usize {
        match self {
            Form::Scalar(_) => 1,
            _ => (0..self.len()).map(|i| self.element(i).count()).sum(),
        }
    }

    /// The names of the scalars, as [`Eval::driven`] has them.
    fn names(&self, of: &str, out: &mut Vec<String>) {
        match self {
            Form::Scalar(_) => out.push(of.to_owned()),
            Form::Array { labels, element, .. } => {
                labels.iter().for_each(|l| element.names(&format!("{of}({l})"), out));
            }
            Form::Pair => (0..2).for_each(|i| self.element(i).names(&format!("{of}.{i}"), out)),
        }
    }
}

/// A variable or a signal that the process assigns.
struct Object {
    name: String,
    mark: String,
    ty: Option<Ty>,
    form: Form,
    is_signal: bool,
    views: Vec<View>,
}

/// An alias of an object or of a part of it (LRM 6.6.2).
#[derive(Clone)]
struct View {
    name: String,
    /// Its declaration, without the last semicolon.
    text: String,
    /// The way to the object or array that it is of, or is of a slice of.
    way: Vec<Way>,
    /// How far from the left of that array it begins, and its length, if it is
    /// not of the whole.
    slice: Option<(usize, usize)>,
    /// With its own index values.
    form: Form,
    /// Whether the elements have the index values of the object.
    is_same: bool,
}

impl View {
    /// The object under its own name.
    fn of(o: &Object) -> Self {
        Self {
            name: o.name.clone(),
            text: String::new(),
            way: Vec::new(),
            slice: None,
            form: o.form.clone(),
            is_same: true,
        }
    }

    /// Whether it is of the whole object.
    fn is_whole(&self) -> bool {
        self.way.is_empty() && self.slice.is_none()
    }
}

/// Aliases of an object and of its aliases.
fn views(o: &Object, rng: &mut Rng) -> Vec<View> {
    let mut out: Vec<View> = Vec::new();
    for k in 0..rng.below(4) {
        let of = match out.len() {
            n if n > 0 && rng.below(2) == 0 => out[rng.below(n)].clone(),
            _ => View::of(o),
        };
        let name = format!("{}_z{k}", o.name);
        let mut view = View { name: name.clone(), ..of.clone() };
        match &of.form {
            Form::Array { labels, element, mark: Some(mark) } => {
                let mut denoted = of.name.clone();
                let mut len = labels.len();
                let mut start = 0;
                if len > 2 && rng.below(2) == 0 {
                    len = 2 + rng.below(len - 2);
                    start = rng.below(labels.len() - len + 1);
                    let word = if labels[0] < labels[1] { "to" } else { "downto" };
                    let _ = write!(denoted, "({} {word} {})", labels[start], labels[start + len - 1]);
                    view.slice = Some((of.slice.map_or(0, |s| s.0) + start, len));
                }
                let part = &labels[start..start + len];
                if rng.below(5) == 0 {
                    // Without a subtype it has the index values it is of.
                    view.text = format!("alias {name} is {denoted}");
                    view.form = Form::Array {
                        labels: part.to_vec(),
                        element: element.clone(),
                        mark: Some(*mark),
                    };
                    out.push(view);
                    continue;
                }
                let least = match *mark {
                    "low" => rng.below(9) as i64 - 4,
                    _ => rng.below(5) as i64,
                };
                let mut own: Vec<i64> = (least..least + len as i64).collect();
                let mut word = "to";
                if rng.below(2) == 0 {
                    own.reverse();
                    word = "downto";
                }
                view.text = format!(
                    "alias {name} : {mark}({} {word} {}) is {denoted}",
                    own[0],
                    own[len - 1]
                );
                view.is_same &= own == part;
                view.form = Form::Array { labels: own, element: element.clone(), mark: Some(*mark) };
            }
            Form::Array { labels, element, mark: None } if o.ty == Some(Ty::Rows) && of.way.is_empty() => {
                let i = rng.below(labels.len());
                view.text = format!("alias {name} is {}({})", of.name, labels[i]);
                view.way.push(Way::At(i));
                view.form = (**element).clone();
            }
            Form::Pair => {
                view.text = format!("alias {name} is {}.h", of.name);
                view.way.push(Way::At(1));
                view.form = of.form.element(1);
            }
            _ => view.text = format!("alias {name} is {}", of.name),
        }
        out.push(view);
    }
    out
}

/// A step into an object, by place from the left.
#[derive(Clone)]
enum Way {
    At(usize),
    Slice(usize, usize),
    /// The value of the expression is the index value, which selects from the
    /// elements from a place on that have these.
    Index { value: usize, start: usize, labels: Vec<i64>, is_same: bool },
}

#[derive(Clone)]
struct To {
    object: usize,
    way: Vec<Way>,
    /// In an aggregate, the length of a slice; none for an element.
    slice: Option<usize>,
}

/// A sequential statement. Expressions are numbers in [`Process::exprs`].
enum St {
    /// The values with their conditions, the last one without, and the names
    /// that get an element or slice each if there are several.
    Assign(Vec<To>, Vec<(usize, Option<usize>)>),
    If(Vec<(usize, Vec<St>)>, Vec<St>),
    /// It leaves everything as it is, and reads what it names.
    Check(Option<usize>),
}

struct Process {
    objects: Vec<Object>,
    /// The text and the type mark of each expression.
    exprs: Vec<(String, String)>,
    /// The variables that each names.
    names: Vec<Vec<usize>>,
    body: Vec<St>,
    text: String,
}

/// What makes a process.
struct Maker<'a> {
    rng: &'a mut Rng,
    of: Process,
    /// The variables that have a value from the start.
    ready: Vec<usize>,
}

/// The names in the text of an expression, with the gaps between them. A
/// literal is no name.
fn pieces(text: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let mut quote = None;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // A qualified expression has the same mark as a character.
        if quote.is_none() && c == '\'' && chars.get(i + 2) == Some(&'\'') {
            out.push((false, chars[i..i + 3].iter().collect()));
            i += 3;
            continue;
        }
        if c == '"' {
            quote = if quote.is_some() { None } else { Some(c) };
        }
        let is_name = quote.is_none() && (c.is_alphanumeric() || c == '_');
        match out.last_mut() {
            Some(last) if last.0 == is_name => last.1.push(c),
            _ => out.push((is_name, c.into())),
        }
        i += 1;
    }
    out
}

impl Maker<'_> {
    /// Add an expression, with variables in place of some of its inputs.
    fn add(&mut self, text: &str, mark: &str) -> (usize, String) {
        let mut out = String::new();
        let mut names = Vec::new();
        let mut list = pieces(text).into_iter().peekable();
        while let Some((is_name, piece)) = list.next() {
            let twin = format!("{piece}_v");
            let of = self.of.objects.iter().position(|o| is_name && o.name == twin);
            let of = of.filter(|v| self.ready.contains(v) || self.rng.below(60) == 0);
            match of.filter(|_| self.rng.below(3) > 0) {
                Some(v) => {
                    names.push(v);
                    // The name of an element has the index values of the
                    // object.
                    let is_all = !list.peek().is_some_and(|n| n.1.starts_with(['(', '\'', '.']));
                    let views = self.of.objects[v].views.iter();
                    let views: Vec<_> = views.filter(|v| is_all && v.is_whole()).collect();
                    match views.is_empty() || self.rng.below(2) == 0 {
                        true => out += &twin,
                        false => out += &views[self.rng.below(views.len())].name,
                    }
                }
                None => out += &piece,
            }
        }
        self.of.exprs.push((out.clone(), mark.to_owned()));
        self.of.names.push(names);
        (self.of.exprs.len() - 1, out)
    }

    fn value(&mut self, ty: Ty, mark: &str) -> (usize, String) {
        let depth = self.rng.below(3);
        let text = expression(ty, depth, self.rng);
        self.add(&text, mark)
    }

    fn condition(&mut self) -> (usize, String) {
        match self.rng.below(40) {
            0 => self.add("true", "boolean"),
            1 => self.add("false", "boolean"),
            _ => self.value(Ty::Boolean, "boolean"),
        }
    }

    /// A random name of a part of an object, with its text and form, and the
    /// mark of its type if it is a slice.
    fn target(&mut self, object: usize, whole: bool) -> (To, String, Form) {
        let of = &self.of.objects[object];
        let views: Vec<&View> = of.views.iter().filter(|v| !whole || v.is_whole()).collect();
        let view = match views.is_empty() || self.rng.below(2) == 0 {
            true => View::of(of),
            false => views[self.rng.below(views.len())].clone(),
        };
        let View { mut form, name: mut text, mut way, mut is_same, mut slice, .. } = view;
        while !whole && form.len() > 0 && self.rng.below(5) > 0 {
            let i = self.rng.below(form.len());
            match &form {
                Form::Array { labels, mark, .. } => {
                    let word = if labels[0] < labels[1] { "to" } else { "downto" };
                    let is_color = matches!(self.of.objects[object].ty, Some(Ty::Colors));
                    match self.rng.below(6) {
                        0 | 1 if mark.is_some() => {
                            let len = 2 + self.rng.below(labels.len() - 2);
                            let start = self.rng.below(labels.len() - len + 1);
                            let _ = write!(
                                text,
                                "({} {word} {})",
                                labels[start],
                                labels[start + len - 1]
                            );
                            slice = Some((slice.map_or(0, |s| s.0) + start, len));
                            form = Form::Array {
                                labels: (0..len as i64).collect(),
                                element: Box::new(form.element(0)),
                                mark: *mark,
                            };
                            break;
                        }
                        2 => {
                            // The index as a place, and as an index value.
                            let last = labels.len() as i64 - 1;
                            let (e, mark) = match is_color {
                                true => (expression(Ty::Color, 0, self.rng), "color"),
                                false => {
                                    let e = expression(Ty::Integer, self.rng.below(2), self.rng);
                                    let least = labels[0].min(labels[last as usize]);
                                    (format!("({e}) mod {} {least:+}", last + 1), "integer")
                                }
                            };
                            let (e, shown) = self.add(&e, mark);
                            let _ = write!(text, "({shown})");
                            way.push(Way::Index {
                                value: e,
                                start: slice.take().map_or(0, |s| s.0),
                                labels: labels.clone(),
                                is_same,
                            });
                        }
                        _ => {
                            match is_color {
                                true => text += &format!("({})", COLORS[i]),
                                false => text += &format!("({})", labels[i]),
                            }
                            way.push(Way::At(slice.take().map_or(0, |s| s.0) + i));
                        }
                    }
                    is_same = true;
                    form = form.element(i);
                }
                Form::Pair => {
                    text += [".f", ".h"][i];
                    way.push(Way::At(i));
                    form = form.element(i);
                }
                Form::Scalar(_) => unreachable!("it has no elements"),
            }
        }
        way.extend(slice.map(|(start, len)| Way::Slice(start, len)));
        (To { object, way, slice: None }, text, form)
    }

    /// A value for a target.
    fn value_for(&mut self, to: &To, form: &Form) -> (usize, String) {
        let object = &self.of.objects[to.object];
        if let (true, Some(ty)) = (to.way.is_empty(), object.ty) {
            let mark = object.mark.clone();
            return self.value(ty, &mark);
        }
        let mut list = |n: usize, ty: Ty| {
            let list: Vec<String> = (0..n).map(|_| expression(ty, 1, self.rng)).collect();
            list
        };
        match form {
            Form::Scalar(ty) => {
                let mark = match ty {
                    Ty::Bit => "bit",
                    _ => "std_logic",
                };
                self.value(*ty, mark)
            }
            Form::Array { labels, element, mark } => {
                let Form::Scalar(ty) = **element else {
                    panic!("an array of arrays is a whole object");
                };
                let list = list(labels.len(), ty).join(" & ");
                match mark {
                    Some(m) => {
                        let mark = format!("{m}(0 to {})", labels.len() - 1);
                        self.add(&format!("({list})"), &mark)
                    }
                    None => self.add(&format!("pair_of'({list})"), "pair_of"),
                }
            }
            Form::Pair => {
                let (f, h) = (list(1, Ty::Bit), list(2, Ty::Logic));
                let text = format!("pair'({}, ({}, {}))", f[0], h[0], h[1]);
                self.add(&text, "pair")
            }
        }
    }

    /// The objects of the process of one of the two classes.
    fn any(&mut self, is_signal: bool) -> usize {
        let list = self.of.objects.iter().enumerate();
        let list: Vec<usize> = list.filter(|(_, o)| o.is_signal == is_signal).map(|o| o.0).collect();
        list[self.rng.below(list.len())]
    }

    /// An assignment to `object` or, if there is none, to any one.
    fn assign(&mut self, object: Option<usize>, whole: bool, out: &mut String) -> St {
        let is_signal = self.rng.below(2) == 0;
        let object = object.unwrap_or_else(|| self.any(is_signal));
        let is_signal = self.of.objects[object].is_signal;
        let (to, mut text, form) = self.target(object, whole);
        let mut targets = vec![to];
        // The names in an aggregate are static (LRM 10.5.2.1, 10.6.2.1).
        let is_static = |to: &To| !to.way.iter().any(|w| matches!(w, Way::Index { .. }));
        // An element, or a slice with its length.
        let part = |form: &Form| match form {
            Form::Scalar(Ty::Logic) => Some(None),
            Form::Array { labels, mark: Some("std_logic_vector"), .. } => Some(Some(labels.len())),
            _ => None,
        };
        let mut count = 0;
        if let (Some(first), false, true) = (part(&form), whole, is_static(&targets[0])) {
            let other = self.any(is_signal);
            let (mut to, shown, form) = self.target(other, false);
            if let Some(second) = part(&form)
                && other != object
                && is_static(&to)
            {
                text = format!("({text}, {shown})");
                (targets[0].slice, to.slice) = (first, second);
                targets.push(to);
                count = first.unwrap_or(1) + second.unwrap_or(1);
            }
        }
        let mut values = Vec::new();
        let mut shown = String::new();
        loop {
            let (value, text) = match targets.len() {
                1 => self.value_for(&targets[0], &form),
                _ => {
                    let list: Vec<String> =
                        (0..count).map(|_| expression(Ty::Logic, 1, self.rng)).collect();
                    let list = list.join(", ");
                    let text = format!("std_logic_vector'({list})");
                    self.add(&text, &format!("std_logic_vector(0 to {})", count - 1))
                }
            };
            shown += &text;
            if self.rng.below(5) > 0 {
                values.push((value, None));
                break;
            }
            let (condition, text) = self.condition();
            let _ = write!(shown, " when {text} else ");
            values.push((value, Some(condition)));
        }
        let word = if is_signal { "<=" } else { ":=" };
        let _ = writeln!(out, "{text} {word} {shown};");
        St::Assign(targets, values)
    }

    fn list(&mut self, depth: usize, count: usize, out: &mut String) -> Vec<St> {
        (0..count).map(|_| self.statement(depth, out)).collect()
    }

    fn statement(&mut self, depth: usize, out: &mut String) -> St {
        match self.rng.below(12) {
            0 => {
                let (e, c) = self.condition();
                let _ = writeln!(out, "assert {c} report \"a\" severity warning;");
                St::Check(Some(e))
            }
            1 => {
                out.push_str(["null;\n", "report \"b\";\n"][self.rng.below(2)]);
                St::Check(None)
            }
            2..=6 if depth > 0 => {
                let mut arms = Vec::new();
                for k in 0..1 + self.rng.below(3) {
                    let (c, text) = self.condition();
                    let _ = writeln!(out, "{} {text} then", ["if", "elsif"][k.min(1)]);
                    let count = self.rng.below(4);
                    arms.push((c, self.list(depth - 1, count, out)));
                }
                let mut otherwise = Vec::new();
                if self.rng.below(3) > 0 {
                    out.push_str("else\n");
                    let count = 1 + self.rng.below(3);
                    otherwise = self.list(depth - 1, count, out);
                }
                out.push_str("end if;\n");
                St::If(arms, otherwise)
            }
            _ => self.assign(None, false, out),
        }
    }
}

fn process(rng: &mut Rng) -> Process {
    let mut objects = Vec::new();
    for (name, ty, mark) in INPUTS {
        if rng.below(3) > 0 {
            objects.push(Object {
                name: format!("{name}_v"),
                mark: mark.to_owned(),
                ty: Some(ty),
                form: form(ty, mark),
                is_signal: false,
                views: Vec::new(),
            });
        }
    }
    const OUTPUTS: [(Option<Ty>, &str); 11] = [
        (Some(Ty::Logic), "std_logic"),
        (Some(Ty::Vector), "std_logic_vector(3 downto 0)"),
        (Some(Ty::Vector), "std_logic_vector(0 to 3)"),
        (Some(Ty::Unsigned), "unsigned(4 downto 1)"),
        (Some(Ty::Bits), "bit_vector(1 to 4)"),
        (Some(Ty::Boolean), "boolean"),
        (Some(Ty::Integer), "integer range 0 to 3"),
        (Some(Ty::Low), "low(1 downto -2)"),
        (Some(Ty::Rows), "rows"),
        (Some(Ty::Colors), "by_color"),
        (None, "pair"),
    ];
    for k in 0..2 + rng.below(3) {
        let (ty, mark) = OUTPUTS[rng.below(OUTPUTS.len())];
        objects.push(Object {
            name: format!("y{k}"),
            mark: mark.to_owned(),
            ty,
            form: ty.map_or(Form::Pair, |t| form(t, mark)),
            is_signal: true,
            views: Vec::new(),
        });
    }
    for o in &mut objects {
        o.views = views(o, rng);
    }
    if objects.iter().all(|o| o.is_signal) {
        return process(rng);
    }
    let of = Process {
        objects,
        exprs: Vec::new(),
        names: Vec::new(),
        body: Vec::new(),
        text: String::new(),
    };
    let mut m = Maker {
        rng,
        of,
        ready: Vec::new(),
    };
    let mut text = String::new();
    let mut body = Vec::new();
    for o in 0..m.of.objects.len() {
        if m.rng.below(12) == 0 {
            continue;
        }
        let form = m.of.objects[o].form.clone();
        if form.len() == 4 && m.rng.below(6) == 0 {
            // Element by element.
            for i in 0..4 {
                let (to, name, element) = {
                    let (mut to, name, seen) = m.target(o, true);
                    to.way.push(Way::At(i));
                    let label = match (&seen, m.of.objects[o].ty) {
                        (_, Some(Ty::Colors)) => COLORS[i].to_owned(),
                        (Form::Array { labels, .. }, _) => labels[i].to_string(),
                        _ => unreachable!("an array has 4 elements"),
                    };
                    (to, format!("{name}({label})"), form.element(i))
                };
                let (value, shown) = m.value_for(&to, &element);
                let word = if m.of.objects[o].is_signal { "<=" } else { ":=" };
                let _ = writeln!(text, "{name} {word} {shown};");
                body.push(St::Assign(vec![to], vec![(value, None)]));
            }
        } else {
            body.push(m.assign(Some(o), true, &mut text));
        }
        if !m.of.objects[o].is_signal {
            m.ready.push(o);
        }
    }
    let count = 2 + m.rng.below(5);
    body.extend(m.list(3, count, &mut text));
    let mut of = m.of;
    (of.body, of.text) = (body, text);
    of
}

/// The scalars from `start` on that a way leads to, up to the first index that
/// is not static, and whether there is one.
fn span(form: &Form, way: &[Way]) -> (usize, usize, bool) {
    let (mut start, mut form) = (0, form.clone());
    for w in way {
        let before = |n: usize| (0..n).map(|i| form.element(i).count()).sum::<usize>();
        match w {
            Way::At(i) => {
                start += before(*i);
                form = form.element(*i);
            }
            Way::Slice(i, len) => return (start + before(*i), len * form.element(0).count(), false),
            Way::Index { start: first, labels, .. } => {
                return (start + before(*first), labels.len() * form.element(0).count(), true);
            }
        }
    }
    (start, form.count(), false)
}

/// Which scalars of each object have a value on every path.
type Known = Vec<Vec<bool>>;

impl Process {
    /// Follow the paths. False where something can be read or left that has no
    /// value from this run, or where the rules of this test do not tell.
    fn is_settled(&self, body: &[St], at: &mut Known, indexed: &HashSet<usize>) -> bool {
        let read = |e: usize, at: &Known| self.names[e].iter().all(|v| at[*v].iter().all(|k| *k));
        body.iter().all(|s| match s {
            St::Check(e) => e.is_none_or(|e| read(e, at)),
            St::Assign(to, values) => {
                let mut list = values.iter().flat_map(|(v, c)| [Some(*v), *c]).flatten();
                if !list.all(|e| read(e, at)) {
                    return false;
                }
                to.iter().all(|t| {
                    let form = &self.objects[t.object].form;
                    let (start, len, dynamic) = span(form, &t.way);
                    let whole = t.way.is_empty();
                    let all = at[t.object].iter().all(|k| *k);
                    // Such an object is one part or has parts that are.
                    if !whole && !all && indexed.contains(&t.object) || dynamic && !all {
                        return false;
                    }
                    let mut indexes = t.way.iter().filter_map(|w| match w {
                        Way::Index { value, .. } => Some(*value),
                        _ => None,
                    });
                    // An index of an alias with index values of its own.
                    let other = |w: &Way| matches!(w, Way::Index { is_same: false, .. });
                    if t.way.iter().any(other) {
                        return false;
                    }
                    let known = indexes.all(|e| read(e, at));
                    if !dynamic {
                        at[t.object][start..start + len].fill(true);
                    }
                    known
                })
            }
            St::If(arms, otherwise) => {
                if !arms.iter().all(|a| read(a.0, at)) {
                    return false;
                }
                let mut ends = Vec::new();
                for body in arms.iter().map(|a| &a.1).chain([otherwise]) {
                    let mut at = at.clone();
                    if !self.is_settled(body, &mut at, indexed) {
                        return false;
                    }
                    ends.push(at);
                }
                for (o, scalars) in at.iter_mut().enumerate() {
                    for (k, s) in scalars.iter_mut().enumerate() {
                        *s = ends.iter().all(|e| e[o][k]);
                    }
                }
                true
            }
        })
    }

    /// Each name that is assigned.
    fn targets<'a>(&'a self, body: &'a [St], out: &mut Vec<&'a To>) {
        for s in body {
            match s {
                St::Check(_) => {}
                St::Assign(to, _) => out.extend(to),
                St::If(arms, otherwise) => {
                    arms.iter().for_each(|a| self.targets(&a.1, out));
                    self.targets(otherwise, out);
                }
            }
        }
    }
}

/// Put the place of each index that has a value into the targets of `body`.
fn fix(body: &mut [St], objects: &[Object], index: &dyn Fn(usize) -> Option<i64>) {
    for s in body {
        match s {
            St::Check(_) => {}
            St::Assign(to, _) => {
                for t in to {
                    let mut form = objects[t.object].form.clone();
                    for w in &mut t.way {
                        if let Way::Index { value, start, labels, .. } = &w
                            && let Some(i) = index(*value)
                        {
                            *w = Way::At(start + labels.iter().position(|l| *l == i).unwrap());
                        }
                        form = form.element(if let Way::At(i) = w { *i } else { 0 });
                    }
                }
            }
            St::If(arms, otherwise) => {
                arms.iter_mut().for_each(|a| fix(&mut a.1, objects, index));
                fix(otherwise, objects, index);
            }
        }
    }
}

/// An execution of a process.
struct Machine<'a> {
    report: &'a WordReport,
    process: &'a Process,
    /// The item of each expression.
    exprs: &'a [Option<ExprId>],
    /// The signals of the block of the expressions.
    signals: HashMap<ObjectId, V>,
    /// The signal for each variable.
    twins: Vec<Option<ObjectId>>,
    values: Vec<V>,
    /// The scalars that this run has given a value.
    known: Known,
}

impl Machine<'_> {
    /// None is an error of the execution, or an expression without an item.
    fn value(&self, e: usize) -> Option<V> {
        let of = Eval {
            d: &self.report.design.units[0],
            w: &self.report.units[0],
            signals: &self.signals,
            known: RefCell::default(),
            hold: None,
            states: &[],
        };
        of.expr(self.exprs[e]?)
    }

    fn run(&mut self, body: &[St]) -> Option<()> {
        for s in body {
            match s {
                St::Check(_) => {}
                St::Assign(to, values) => {
                    let mut chosen = None;
                    for (v, c) in values {
                        let is = c.map_or(Some(true), |c| Some(self.value(c)?.int() == 1))?;
                        if is {
                            chosen = Some(self.value(*v)?);
                            break;
                        }
                    }
                    let v = chosen?;
                    // The indexes of all of the target come first.
                    let mut places = Vec::new();
                    for t in to {
                        let mut form = self.process.objects[t.object].form.clone();
                        let mut way = Vec::new();
                        for w in &t.way {
                            let at = match w {
                                Way::Index { value, start, labels, .. } => {
                                    let i = self.value(*value)?.int();
                                    Way::At(start + labels.iter().position(|l| *l == i)?)
                                }
                                w => w.clone(),
                            };
                            if let Way::At(i) = at {
                                form = form.element(i);
                            }
                            way.push(at);
                        }
                        places.push(way);
                    }
                    let mut next = 0;
                    for (t, way) in to.iter().zip(&places) {
                        let v = match (to.len(), t.slice) {
                            (1, _) => v.clone(),
                            (_, None) => v.list()[next].clone(),
                            (_, Some(len)) => V::List(v.list()[next..next + len].to_vec()),
                        };
                        next += t.slice.unwrap_or(1);
                        store(&mut self.values[t.object], way, v);
                        let form = &self.process.objects[t.object].form;
                        let (start, len, _) = span(form, way);
                        self.known[t.object][start..start + len].fill(true);
                        if let Some(twin) = self.twins[t.object] {
                            self.signals.insert(twin, self.values[t.object].clone());
                        }
                    }
                }
                St::If(arms, otherwise) => {
                    let mut body = otherwise;
                    for (c, list) in arms {
                        if self.value(*c)?.int() == 1 {
                            body = list;
                            break;
                        }
                    }
                    self.run(body)?;
                }
            }
        }
        Some(())
    }
}

/// Give the part of `at` that `way` leads to the value `v`.
fn store(at: &mut V, way: &[Way], v: V) {
    let Some((w, rest)) = way.split_first() else {
        *at = v;
        return;
    };
    let V::List(list) = at else {
        panic!("a part of a scalar");
    };
    match w {
        Way::At(i) => store(&mut list[*i], rest, v),
        Way::Slice(i, len) => list[*i..i + len].clone_from_slice(v.list()),
        Way::Index { .. } => unreachable!("it has its place"),
    }
}

/// The initial value of an object of a form: the left one of each scalar (LRM
/// 6.4.2.3, 6.4.2.4).
fn initial(form: &Form) -> V {
    match form {
        Form::Scalar(_) => V::Int(0),
        _ => V::List((0..form.len()).map(|i| initial(&form.element(i))).collect()),
    }
}

/// The process with all signals in its list and with one missing, and the
/// block with its expressions.
fn source(p: &Process, missing: usize) -> String {
    let mut text = String::from(HEADER);
    let declare = |text: &mut String, class: &str, is_signal: bool| {
        for o in p.objects.iter().filter(|o| o.is_signal == is_signal) {
            let _ = writeln!(text, "{class} {} : {};", o.name, o.mark);
            o.views.iter().for_each(|v| *text += &format!("{};\n", v.text));
        }
    };
    let list = INPUTS.iter().map(|i| i.0).enumerate();
    let list: Vec<&str> = list.filter(|i| i.0 != missing).map(|i| i.1).collect();
    for (k, list) in ["all", &list.join(", ")].into_iter().enumerate() {
        let _ = writeln!(text, "b{k} : block");
        for (name, _, mark) in INPUTS {
            let _ = writeln!(text, "signal {name} : {mark};");
        }
        declare(&mut text, "signal", true);
        let _ = writeln!(text, "begin\np{k} : process ({list})");
        declare(&mut text, "variable", false);
        let _ = writeln!(text, "begin\n{}end process;", p.text);
        if k == 0 {
            text.push_str("twins : block\n");
            declare(&mut text, "signal", false);
            for (i, (_, mark)) in p.exprs.iter().enumerate() {
                let _ = writeln!(text, "signal x{i} : {mark};");
            }
            text.push_str("begin\n");
            for (i, (e, _)) in p.exprs.iter().enumerate() {
                let _ = writeln!(text, "e{i} : x{i} <= {e};");
            }
            text.push_str("end block;\n");
        }
        text.push_str("end block;\n");
    }
    text.push_str("end architecture;\n");
    text
}

/// The items of a process leave its signals as its executions do, one after
/// the other, where some keep a value of a signal or read one that an earlier
/// execution has left in a variable (WS-5, WS-6, WS-8). A process that does
/// neither has items, and one without a signal in its list has some just where
/// no result reads it. Where items have settled values they are those of the
/// process after further runs for the same inputs, none of which is an error, until
/// nothing changes. `WORD_SEED`, `WORD_PROCESSES` and `WORD_SETS` run others.
#[test]
fn processes_leave_what_their_statements_do() {
    let count = number("WORD_PROCESSES", if cfg!(debug_assertions) { 40 } else { 600 });
    let sets = number("WORD_SETS", 10);
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0005);
    let inputs: Vec<u64> = (0..count).collect();
    let results = pool::map(&inputs, |i| format!("process {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let mut p = process(&mut rng);
        let missing = rng.below(INPUTS.len());
        // One that stores a 'Z' is refused.
        if rng.below(8) > 0 {
            p.text = p.text.replace('Z', "W");
            p.exprs.iter_mut().for_each(|e| e.0 = e.0.replace('Z', "W"));
        }
        let text = source(&p, missing);
        let s = r.load(&[("t.vhd", "work", &text)]);
        let report = s.word(&ElabRequest::new("work", "top"), WordLimits::default()).unwrap();
        let errors: Vec<_> = (report.diagnostics.iter())
            .filter(|(_, d)| d.severity == Severity::Error)
            .map(|(_, d)| (&text[d.span.range.start..], &d.message))
            .map(|(at, m)| format!("{m}: {}", at.lines().next().unwrap_or_default()))
            .collect();
        assert!(errors.is_empty(), "{errors:#?}\n{text}");
        check_report(&report);
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let find = |label: &str| {
            let of = |p: &design::Process| p.label.as_ref().is_some_and(|l| l.as_str() == label);
            d.unit.processes.iter().position(of).unwrap()
        };
        let objects = |process: usize| {
            let region = d.unit.processes[process].region;
            let list = (0..).map(ObjectId).zip(&d.unit.objects);
            list.filter(|(_, o)| o.region == region && !matches!(o.kind, ObjectKind::Variable { .. }))
                .map(|(i, o)| (o.name.as_str(), i))
                .collect::<HashMap<&str, ObjectId>>()
        };
        let exprs: Vec<_> = (0..p.exprs.len())
            .map(|i| match &w.processes[find(&format!("e{i}"))].outcome {
                Outcome::Items(list) => match (list.as_slice(), &w.items[list[0].index()].kind) {
                    ([_], ItemKind::Assign { data }) => Some(*data),
                    // It is 'Z' in part.
                    _ => None,
                },
                Outcome::Refused(_) => None,
            })
            .collect();
        let shown = || format!("{text}\n{}", dump::word(&report));

        // An index with a value makes a static name (LRM 8.1, 9.4.3).
        let index = |e: usize| match &w.exprs[exprs[e]?.index()].kind {
            ExprKind::Design(design::ExprKind::Value(Value::Integer(i))) => Some(*i),
            _ => None,
        };
        fix(&mut p.body, &p.objects, &index);

        // What has to be, by the paths.
        let mut targets = Vec::new();
        p.targets(&p.body, &mut targets);
        let mut driven = p.objects.iter().map(|o| vec![false; o.form.count()]).collect::<Known>();
        let mut indexed = HashSet::new();
        for t in &targets {
            let (start, len, dynamic) = span(&p.objects[t.object].form, &t.way);
            driven[t.object][start..start + len].fill(true);
            if dynamic {
                indexed.insert(t.object);
            }
        }
        let unset = || p.objects.iter().map(|o| vec![false; o.form.count()]).collect::<Known>();
        let mut at = unset();
        let mut has_items = p.is_settled(&p.body, &mut at, &indexed);
        for (o, driven) in p.objects.iter().zip(&driven).zip(&at).filter(|o| o.0.0.is_signal).map(|((_, d), a)| (d, a)) {
            has_items &= o.iter().zip(driven).all(|(d, a)| !d || *a);
        }
        let [first, second] = ["p0", "p1"].map(find);
        let refusal = |p: usize| match &w.processes[p].outcome {
            Outcome::Items(_) => None,
            Outcome::Refused(r) => Some(&w.refusals[r.index()]),
        };
        if let (true, Some(r)) = (has_items, refusal(first)) {
            assert!(r.message.contains("'Z'"), "{}: {}", r.message, shown());
        }
        match (refusal(first), refusal(second)) {
            (None, second) => {
                let id = objects(first)[INPUTS[missing].0];
                let Outcome::Items(list) = &w.processes[first].outcome else {
                    unreachable!("it is not refused");
                };
                let mut todo = Vec::new();
                list.iter().for_each(|i| w.items[i.index()].operands(&mut todo));
                let mut seen = HashSet::new();
                let mut reads = false;
                while let Some(e) = todo.pop() {
                    if seen.insert(e) {
                        let kind = &w.exprs[e.index()].kind;
                        reads |= matches!(kind, ExprKind::Design(design::ExprKind::Object(o)) if *o == id);
                        kind.operands(&mut todo);
                    }
                }
                let reason = second.map(|r| r.reason);
                assert_eq!(reason, reads.then_some(Reason::Sensitivity), "{}", shown());
                if let Some(r) = second {
                    assert!(r.message.contains(INPUTS[missing].0), "{}", r.message);
                }
            }
            (Some(a), second) => {
                // The list comes before what is stored.
                let is_stored =
                    matches!(a.reason, Reason::Unsettled | Reason::StateMix | Reason::StoredOff);
                let second = second.unwrap_or_else(|| panic!("{}", shown()));
                if !(is_stored && second.reason == Reason::Sensitivity) {
                    assert_eq!((second.reason, &second.message), (a.reason, &a.message), "{}", shown());
                }
            }
        }

        let (mut compared, mut left, mut later) = (0, 0, 0);
        let names = objects(find("e0"));
        let outer = [first, second].map(objects);
        let items = [first, second].map(|p| match &w.processes[p].outcome {
            Outcome::Items(list) => list.iter().map(|i| &w.items[i.index()]).collect(),
            Outcome::Refused(_) => Vec::new(),
        });
        let is_settled = items[0].iter().any(|i| i.settled);
        assert_eq!(is_settled, !w.processes[first].early.is_empty(), "{}", shown());
        // What the items have stored, each in its place, and the states.
        let stored = |i: &&Item| match &i.kind {
            ItemKind::Latch { initial, .. } => Some(from_value(&initial.value)),
            _ => None,
        };
        let mut stored = [0, 1].map(|p| items[p].iter().map(stored).collect::<Vec<_>>());
        let mut states = vec![V::Int(0); w.states.len()];
        for (item, v) in items.iter().flatten().zip(stored.iter().flatten()) {
            if let Driven::State(s) = item.target.of {
                states[s.index()] = v.clone().expect("a state is a latch");
            }
        }
        let mut m = Machine {
            report: &report,
            process: &p,
            exprs: &exprs,
            signals: HashMap::new(),
            twins: (p.objects.iter())
                .map(|o| (!o.is_signal).then(|| names[o.name.as_str()]))
                .collect(),
            values: p.objects.iter().map(|o| initial(&o.form)).collect(),
            known: unset(),
        };
        for (t, v) in m.twins.iter().zip(&m.values) {
            m.signals.extend(t.map(|t| (t, v.clone())));
        }
        for set in 0..sets {
            let mut of = [HashMap::new(), HashMap::new()];
            for (name, ty, mark) in INPUTS {
                let v = match set {
                    0 => initial(&form(ty, mark)),
                    _ => literal(ty, &mut rng).1,
                };
                for (of, names) in of.iter_mut().zip(&outer) {
                    of.insert(names[name], v.clone());
                }
            }
            let before = (m.values.clone(), m.signals.clone());
            m.signals.extend(of[0].iter().map(|(o, v)| (*o, v.clone())));
            m.known = unset();
            if m.run(&p.body).is_none() {
                // An error ends the simulation: go on with other inputs.
                (m.values, m.signals) = before;
                continue;
            }
            let mut runs = 0;
            let mut is_open = is_settled;
            while is_open {
                let before = m.values.clone();
                assert!(m.run(&p.body).is_some(), "an error in a further run: {}", shown());
                is_open = m.values != before;
                runs += usize::from(is_open);
                assert!(runs <= 64, "it does not settle: {}", shown());
            }
            later += usize::from(runs > 0);
            let mut expected = HashMap::new();
            let mut is_kept = false;
            for (k, o) in p.objects.iter().enumerate().filter(|o| o.1.is_signal) {
                let mut names = Vec::new();
                o.form.names(&o.name, &mut names);
                let values = scalars(&m.values[k]);
                for (i, (name, v)) in names.into_iter().zip(values).enumerate() {
                    if driven[k][i] {
                        is_kept |= !m.known[k][i];
                        expected.insert(name, v);
                    }
                }
            }
            left += usize::from(is_kept && refusal(first).is_none());
            // Once with what the states had before and once with what they have
            // then, for which their events run the items again.
            for _ in 0..2 {
                let mut next = states.clone();
                for (k, signals) in of.iter().enumerate() {
                    if items[k].is_empty() {
                        continue;
                    }
                    let mut result = HashMap::new();
                    for (item, stored) in items[k].iter().zip(&mut stored[k]) {
                        let of = Eval {
                            d,
                            w,
                            signals,
                            known: RefCell::default(),
                            hold: stored.clone(),
                            states: &states,
                        };
                        let value = |e| of.expr(e).unwrap_or_else(|| panic!("an error: {}", shown()));
                        let v = match &item.kind {
                            ItemKind::Assign { .. } | ItemKind::Tristate { .. } => {
                                of.given(item).unwrap_or_else(|| panic!("an error: {}", shown()))
                            }
                            ItemKind::Latch { enable, data, .. } => {
                                if value(*enable).int() == 1 {
                                    *stored = Some(value(*data));
                                }
                                stored.clone().unwrap()
                            }
                            k => unreachable!("no edge gives {k:?}"),
                        };
                        match item.target.of {
                            Driven::State(s) => next[s.index()] = v,
                            _ => of.driven(item, &v, &mut result),
                        }
                    }
                    assert!(result == expected, "{result:?}, not {expected:?}: {}", shown());
                    compared += 1;
                }
                states = next;
            }
        }
        let count = usize::from(refusal(first).is_none());
        let second = usize::from(refusal(second).is_none());
        [count, second, compared, left, usize::from(is_settled), later]
    });
    let sum = |i: usize| results.iter().map(|r| r[i]).sum::<usize>();
    let [items, second, compared, left, settled, later] = [0, 1, 2, 3, 4, 5].map(sum);
    println!(
        "{items} of {count} processes with items, {second} with a signal missing, {compared} \
         executions compared, {left} of them after one that keeps a value; {settled} processes \
         with settled values, {later} executions of them that take more than one run"
    );
    assert!(items as u64 * 3 > count, "{items} of {count} have items");
    assert!(compared > items && left > 0 && second > 0 && second < items);
}
