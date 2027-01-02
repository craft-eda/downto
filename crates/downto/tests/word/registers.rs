//! Generated processes that store values, at edges, under levels and in
//! variables, and a model of their simulation (WS-5 to WS-8).
//!
//! The model knows nothing of the stage. Each expression and statement is made
//! as text and, next to it, as a function of the signals. The process is
//! simulated by the cycle (LRM 14.7.5): all signals get their values, those
//! that change have an event, and the process runs if it waits for one of
//! them. The items are simulated by the same rules as their defining processes
//! (WS-4). After every cycle, delta cycles included, both have to drive the
//! same values.
use super::common::{mutate::Rng, pool};
use super::{AND, Eval, NOT, Reused, V, check_report, logic, number, static_range, values};
use downto::api::{ElabRequest, Severity, WordLimits};
use downto::design::{self, ExprId, ObjectId, Value};
use downto::dump;
use downto::word::{Driven, ExprKind, Item, ItemKind, Outcome, Start, WordUnit};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[path = "flow.rs"]
mod flow;
#[path = "calls.rs"]
mod calls;
use flow::{Choices, Flow, Pace};

/// The signals: the name, the subtype, the index values from the left and how
/// many values an element has. The last ones are those that the process
/// drives.
const SIGNALS: [(&str, &str, &[i64], i64); 15] = [
    ("c", "std_logic", &[], 9),
    ("k", "std_logic", &[], 9),
    ("b", "bit", &[], 2),
    ("t", "boolean", &[], 2),
    ("v", "std_logic_vector(0 to 1)", &[0, 1], 9),
    ("r", "std_logic", &[], 9),
    ("s", "std_logic", &[], 9),
    ("en", "std_logic", &[], 9),
    ("e", "std_logic", &[], 9),
    ("d", "std_logic_vector(3 downto 0)", &[3, 2, 1, 0], 9),
    ("i", "integer range 0 to 3", &[], 4),
    ("y0", "std_logic_vector(3 downto 0)", &[3, 2, 1, 0], 9),
    ("y1", "std_logic_vector(0 to 3)", &[0, 1, 2, 3], 9),
    ("y2", "std_logic", &[], 9),
    // A port, of one of the modes of `MODES`.
    ("q", "std_logic", &[], 9),
];
const PORT: usize = 14;
const MODES: [&str; 3] = ["inout", "out", "buffer"];
const INPUTS: usize = 11;

/// The names of the parts of an output that a target can have: each with the
/// output and the places of its elements from the left.
const PARTS: [(&str, usize, &[usize]); 19] = [
    ("y0", 11, &[0, 1, 2, 3]),
    ("y0", 11, &[0, 1, 2, 3]),
    ("y0(3)", 11, &[0]),
    ("y0(2 downto 1)", 11, &[1, 2]),
    ("y0(0)", 11, &[3]),
    ("y0a", 11, &[0, 1, 2, 3]),
    ("y0a(6)", 11, &[1]),
    ("y0a(7 to 8)", 11, &[2, 3]),
    ("y1", 12, &[0, 1, 2, 3]),
    ("y1", 12, &[0, 1, 2, 3]),
    ("y1b", 12, &[1, 2]),
    ("y1b(0)", 12, &[2]),
    ("y1(3)", 12, &[3]),
    ("y2", 13, &[0]),
    ("y2", 13, &[0]),
    ("y2", 13, &[0]),
    ("q", 14, &[0]),
    ("q", 14, &[0]),
    ("q", 14, &[0]),
];

/// The variables: the name, the subtype and the number of elements. The last
/// one is an integer.
const VARIABLES: [(&str, &str, usize); 4] = [
    ("x", "std_logic", 1),
    ("z", "std_logic_vector(3 downto 0)", 4),
    ("m", "pair", 3),
    ("n", "integer range 0 to 3", 1),
];
const NUMBER: usize = 3;
/// The parts of the variables but for the last one, as in `PARTS`.
const STORES: [(&str, usize, &[usize]); 14] = [
    ("x", 0, &[0]),
    ("x", 0, &[0]),
    ("x", 0, &[0]),
    ("z", 1, &[0, 1, 2, 3]),
    ("z", 1, &[0, 1, 2, 3]),
    ("z", 1, &[0, 1, 2, 3]),
    ("z(3)", 1, &[0]),
    ("z(2 downto 1)", 1, &[1, 2]),
    ("za(1 to 2)", 1, &[1, 2]),
    ("za(3)", 1, &[3]),
    ("m.a", 2, &[0]),
    ("m.f", 2, &[1, 2]),
    ("m.f(1)", 2, &[2]),
    ("m", 2, &[0, 1, 2]),
];
const PAIR: &str = "type pair is record a : std_logic; f : std_logic_vector(0 to 1); end record;\n";
const ALIASES: &str = "alias y0a : std_logic_vector(5 to 8) is y0;\n\
                       alias y1b : std_logic_vector(1 downto 0) is y1(1 to 2);\n";

/// A scalar of a signal.
type Scalar = (usize, usize);

/// What a process sees in a cycle.
#[derive(Clone)]
struct Now {
    values: Vec<Vec<i64>>,
    /// Those before the last event on each.
    last: Vec<Vec<i64>>,
    events: HashSet<Scalar>,
    /// The scalars on which there was an event in the cycle before.
    before: HashSet<Scalar>,
    /// The variables of the process.
    variables: Vec<Vec<i64>>,
    /// The parameters of the loops, and then the counters of those without
    /// one, by depth.
    loops: Vec<i64>,
}

type Function = Rc<dyn Fn(&Now) -> Vec<i64>>;

/// An expression: its text, its value, and what it reads.
#[derive(Clone)]
struct Ex {
    text: String,
    value: Function,
    reads: Vec<Scalar>,
    /// The signals of which it reads the attribute `stable`.
    stable: Vec<Scalar>,
}

impl Ex {
    fn new(text: impl Into<String>, reads: Vec<Scalar>, value: impl Fn(&Now) -> Vec<i64> + 'static) -> Self {
        let (text, value) = (text.into(), Rc::new(value));
        Self { text, value, reads, stable: Vec::new() }
    }

    fn holds(&self, now: &Now) -> bool {
        (self.value)(now)[0] == 1
    }

    fn with(self, word: &str, other: Self, f: impl Fn(bool, bool) -> bool + 'static) -> Self {
        let text = format!("({}) {word} ({})", self.text, other.text);
        let (a, b) = (self.value, other.value);
        let mut out = Self::new(text, [self.reads, other.reads].concat(), move |n| {
            vec![i64::from(f(a(n)[0] == 1, b(n)[0] == 1))]
        });
        out.stable = [self.stable, other.stable].concat();
        out
    }

    fn and(self, other: Self) -> Self {
        self.with("and", other, |a, b| a && b)
    }

    fn or(self, other: Self) -> Self {
        self.with("or", other, |a, b| a || b)
    }

    fn not(self) -> Self {
        let value = self.value.clone();
        Self {
            text: format!("not ({})", self.text),
            value: Rc::new(move |n| vec![1 - value(n)[0]]),
            ..self
        }
    }
}

enum St {
    /// The output, the places in it, and an index expression that chooses one
    /// of these by its value.
    Assign { of: usize, at: Vec<usize>, index: Option<Ex>, values: Vec<(Ex, Option<Ex>)> },
    /// The name and what an assignment to a signal has.
    Variable { name: &'static str, of: usize, at: Vec<usize>, index: Option<Ex>, value: Ex },
    If(Vec<(Ex, Vec<St>)>, Vec<St>),
    Null,
    /// A loop at a depth, with a label, and what decides about its iterations.
    Loop { depth: usize, label: usize, pace: Pace, body: Vec<St> },
    /// `next` or `exit` of the loop at the depth, which has to be named if it
    /// is not the innermost one.
    Jump { is_next: bool, depth: usize, label: Option<usize>, condition: Option<Ex> },
    /// A case statement, or a selected assignment.
    Case { matching: bool, select: Option<String>, selector: Ex, arms: Vec<(Choices, Vec<St>)> },
}

fn all(signal: usize) -> Vec<Scalar> {
    (0..SIGNALS[signal].2.len().max(1)).map(|i| (signal, i)).collect()
}

/// The clocks: the name and the scalar.
const CLOCKS: [(&str, Scalar); 5] =
    [("c", (0, 0)), ("k", (1, 0)), ("b", (2, 0)), ("t", (3, 0)), ("v(1)", (4, 1))];

struct Maker<'a> {
    rng: &'a mut Rng,
    /// The clocks of the process.
    clocks: Vec<usize>,
    /// Whether the variable has a value from this run.
    has_variable: bool,
    /// Whether the variables are read without one.
    is_free: bool,
    /// Whether an edge can stand anywhere.
    is_wild: bool,
    /// Whether it makes loops and case statements, and how many loops are
    is_flow: bool,
    loops: usize,
    /// Whether the loop at each depth counts in a variable.
    counts: [bool; flow::DEPTH],
    /// The labels of the loops around the statement, and the next one.
    labels: Vec<usize>,
    label: usize,
}

impl Maker<'_> {
    fn literal(&mut self) -> i64 {
        // A stored 'Z' is refused.
        match self.rng.below(60) {
            0 => 4,
            n if n < 40 => 2 + (n as i64 & 1),
            _ => [0, 1, 5, 6, 7, 8][self.rng.below(6)],
        }
    }

    fn scalar(&mut self, depth: usize) -> Ex {
        if self.loops > 0 && self.rng.below(3) == 0 {
            return self.element();
        }
        match self.rng.below(if depth == 0 { 6 } else { 9 }) {
            0 | 1 => {
                let v = self.literal();
                let c = super::LOGIC.as_bytes()[v as usize] as char;
                Ex::new(format!("'{c}'"), vec![], move |_| vec![v])
            }
            2 => Ex::new("e", vec![(8, 0)], |n| n.values[8].clone()),
            3 => {
                let i = self.rng.below(4);
                Ex::new(format!("d({})", 3 - i), vec![(9, i)], move |n| vec![n.values[9][i]])
            }
            4 if self.is_free => self.stored(1),
            4 if self.has_variable => Ex::new("x", vec![], |n| n.variables[0].clone()),
            4 => Ex::new("d(i)", [all(9), all(10)].concat(), |n| {
                vec![n.values[9][3 - n.values[10][0] as usize]]
            }),
            5 => {
                let i = self.rng.below(4);
                Ex::new(format!("y1({i})"), vec![(12, i)], move |n| vec![n.values[12][i]])
            }
            6 => {
                let a = self.scalar(0);
                let f = a.value.clone();
                Ex::new(format!("(not {})", a.text), a.reads, move |n| {
                    vec![logic(NOT.as_bytes()[f(n)[0] as usize])]
                })
            }
            _ => {
                let (a, b) = (self.scalar(depth - 1), self.scalar(depth - 1));
                let (f, g) = (a.value.clone(), b.value.clone());
                let text = format!("({} and {})", a.text, b.text);
                Ex::new(text, [a.reads, b.reads].concat(), move |n| {
                    vec![logic(AND[f(n)[0] as usize].as_bytes()[g(n)[0] as usize])]
                })
            }
        }
    }

    /// A part of a variable with `len` elements.
    fn stored(&mut self, len: usize) -> Ex {
        let is = |p: &&(&'static str, usize, &'static [usize])| p.2.len() == len && p.0 != "m";
        let parts: Vec<_> = STORES.iter().filter(is).collect();
        let (name, of, at) = *parts[self.rng.below(parts.len())];
        if len == 1 && self.rng.below(12) == 0 {
            return Ex::new("z(i)", all(10), |n| vec![n.variables[1][3 - n.values[10][0] as usize]]);
        }
        Ex::new(name, vec![], move |n| at.iter().map(|i| n.variables[of][*i]).collect())
    }

    /// A value with `len` elements computed from variables alone.
    fn computed(&mut self, len: usize) -> Ex {
        let x = self.stored(len);
        if self.rng.below(3) > 0 {
            return x;
        }
        let f = x.value;
        Ex::new(format!("(not {})", x.text), x.reads, move |n| {
            f(n).into_iter().map(|v| logic(NOT.as_bytes()[v as usize])).collect()
        })
    }

    /// An assignment to a variable.
    fn store(&mut self) -> St {
        if self.loops > 0 && self.rng.below(3) > 0 {
            return self.store_element();
        }
        if self.rng.below(5) == 0 {
            let value = match self.rng.below(3) {
                0 => Ex::new("i", all(10), |n| n.values[10].clone()),
                1 => Ex::new("0", vec![], |_| vec![0]),
                _ => Ex::new("(n + 1) mod 4", vec![], |n| vec![(n.variables[NUMBER][0] + 1) % 4]),
            };
            return St::Variable { name: "n", of: NUMBER, at: vec![0], index: None, value };
        }
        let (name, of, at) = STORES[self.rng.below(STORES.len())];
        if name == "m" {
            let (a, f) = (self.scalar(0), self.value(2));
            let (g, h) = (a.value.clone(), f.value.clone());
            let text = format!("({}, {})", a.text, f.text);
            let value = Ex::new(text, [a.reads, f.reads].concat(), move |n| [g(n), h(n)].concat());
            return St::Variable { name, of, at: at.to_vec(), index: None, value };
        }
        if name == "z" && self.rng.below(5) == 0 {
            let index = Ex::new("i", all(10), |n| vec![3 - n.values[10][0]]);
            return St::Variable { name, of, at: at.to_vec(), index: Some(index), value: self.scalar(1) };
        }
        St::Variable { name, of, at: at.to_vec(), index: None, value: self.value(at.len()) }
    }

    /// A value with `len` elements.
    fn value(&mut self, len: usize) -> Ex {
        if self.is_free && self.rng.below(4) == 0 {
            return self.computed(len);
        }
        if len == 1 {
            return self.scalar(1);
        }
        let whole = |s: usize| Ex::new(SIGNALS[s].0, all(s), move |n| n.values[s].clone());
        match self.rng.below(8) {
            0 | 1 if len == 4 => whole(9),
            2 if len == 4 => whole(11),
            3 if len == 4 => Ex::new("(not y1)", all(12), |n| {
                let v = n.values[12].iter();
                v.map(|v| logic(NOT.as_bytes()[*v as usize])).collect()
            }),
            4 if len == 4 => Ex::new("(y0(2 downto 0) & e)", [&all(11)[1..], &[(8, 0)]].concat(), |n| {
                [&n.values[11][1..], &n.values[8][..]].concat()
            }),
            _ => {
                let list: Vec<Ex> = (0..len).map(|_| self.scalar(0)).collect();
                let text: Vec<&str> = list.iter().map(|x| x.text.as_str()).collect();
                let text = format!("std_logic_vector'({})", text.join(", "));
                let reads = list.iter().flat_map(|x| x.reads.clone()).collect();
                let list: Vec<_> = list.into_iter().map(|x| x.value).collect();
                Ex::new(text, reads, move |n| list.iter().flat_map(|f| f(n)).collect())
            }
        }
    }

    /// A comparison of a signal with a literal.
    fn level(&mut self) -> Ex {
        if self.is_free && self.rng.below(6) == 0 {
            return match self.rng.below(2) {
                0 => {
                    let v = self.rng.below(4) as i64;
                    Ex::new(format!("n = {v}"), vec![], move |n| vec![i64::from(n.variables[NUMBER][0] == v)])
                }
                _ => Ex::new("x = '1'", vec![], |n| vec![i64::from(n.variables[0][0] == 3)]),
            };
        }
        let s = [5, 6, 7, 7, 8, 0][self.rng.below(6)];
        let v = [3, 3, 3, 2, 2, 7, 1][self.rng.below(7)];
        self.is(s, v)
    }

    fn is(&mut self, s: usize, v: i64) -> Ex {
        let c = super::LOGIC.as_bytes()[v as usize] as char;
        let text = format!("{} = '{c}'", SIGNALS[s].0);
        Ex::new(text, vec![(s, 0)], move |n| vec![i64::from(n.values[s][0] == v)])
    }

    fn condition(&mut self) -> Ex {
        if self.is_wild && self.rng.below(5) == 0 {
            return self.edge();
        }
        if self.loops > 0 && self.rng.below(3) == 0 {
            return self.at_loop();
        }
        match self.rng.below(9) {
            0 => self.level().and(self.level()),
            1 => self.level().or(self.level()),
            2 => self.level().not(),
            3 => {
                let v = self.rng.below(4) as i64;
                Ex::new(format!("i = {v}"), all(10), move |n| vec![i64::from(n.values[10][0] == v)])
            }
            _ => self.level(),
        }
    }

    /// An edge of one of the clocks.
    fn edge(&mut self) -> Ex {
        let (name, at) = CLOCKS[self.clocks[self.rng.below(self.clocks.len())]];
        let rises = self.rng.below(3) > 0;
        let is_logic = SIGNALS[at.0].3 == 9;
        let of = move |n: &Now, last: bool| if last { n.last[at.0][at.1] } else { n.values[at.0][at.1] };
        // To_X01 of the logic package, or the value of a type with two.
        let is_level = move |v: i64, one: bool| match is_logic {
            true => [[2, 6], [3, 7]][usize::from(one)].contains(&v),
            false => v == i64::from(one),
        };
        let form = self.rng.below(7);
        if form < 3 {
            let text = format!("{}_edge({name})", if rises { "rising" } else { "falling" });
            return Ex::new(text, vec![at], move |n| {
                let is = is_level(of(n, true), !rises) && is_level(of(n, false), rises);
                vec![i64::from(n.events.contains(&at) && is)]
            });
        }
        let exact = i64::from(rises) + if is_logic { 2 } else { 0 };
        let literal = |v: i64| match (is_logic, at.0) {
            (true, _) => format!("'{}'", super::LOGIC.as_bytes()[v as usize] as char),
            (_, 2) => format!("'{v}'"),
            _ => format!("{}", v == 1),
        };
        let level = match at.0 == 3 && self.rng.below(2) == 0 {
            true => format!("{}{name}", if rises { "" } else { "not " }),
            false => format!("{name} = {}", literal(exact)),
        };
        let level = Ex::new(level, vec![at], move |n| vec![i64::from(of(n, false) == exact)]);
        let event = match self.rng.below(3) {
            0 => {
                let mut x = Ex::new(format!("not {name}'stable"), vec![at], move |n| {
                    vec![i64::from(n.events.contains(&at))]
                });
                x.stable.push(at);
                x
            }
            _ => Ex::new(format!("{name}'event"), vec![at], move |n| {
                vec![i64::from(n.events.contains(&at))]
            }),
        };
        let mut list = vec![event, level];
        if self.rng.below(4) == 0 {
            let from = if is_logic { self.rng.below(9) as i64 } else { 1 - exact };
            let text = format!("{name}'last_value = {}", literal(from));
            list.push(Ex::new(text, vec![at], move |n| vec![i64::from(of(n, true) == from)]));
        }
        if self.rng.below(2) == 0 {
            list.reverse();
        }
        if self.rng.below(4) == 0 {
            let at = self.rng.below(list.len() + 1);
            list.insert(at, self.level());
        }
        list.into_iter().reduce(Ex::and).unwrap()
    }

    /// An assignment to one of the outputs `of`.
    fn assign(&mut self, of: &[usize]) -> St {
        if self.is_flow && self.rng.below(5) == 0 {
            return self.selected(of);
        }
        if self.loops > 0 && self.rng.below(3) > 0 {
            return self.assign_element(of);
        }
        let parts: Vec<_> = PARTS.iter().filter(|p| of.contains(&p.1)).collect();
        let (name, of, at) = *parts[self.rng.below(parts.len())];
        let dynamic = name == SIGNALS[of].0 && at.len() == 4 && self.rng.below(5) == 0;
        let mut values = Vec::new();
        loop {
            let v = match self.rng.below(12) {
                // What it has.
                0 if !dynamic => Ex::new(name, at.iter().map(|i| (of, *i)).collect(), move |n| {
                    at.iter().map(|i| n.values[of][*i]).collect()
                }),
                _ => self.value(if dynamic { 1 } else { at.len() }),
            };
            if self.rng.below(8) > 0 {
                values.push((v, None));
                break;
            }
            values.push((v, Some(self.condition())));
            if self.rng.below(3) == 0 {
                break;
            }
        }
        let index = dynamic.then(|| {
            let down = of == 11;
            Ex::new("i", all(10), move |n| {
                vec![if down { 3 - n.values[10][0] } else { n.values[10][0] }]
            })
        });
        St::Assign { of, at: at.to_vec(), index, values }
    }

    /// Statements behind an edge.
    fn body(&mut self, depth: usize, of: &[usize]) -> Vec<St> {
        let had = self.has_variable;
        let count = 1 + self.rng.below(3);
        let list = (0..count).map(|_| match self.rng.below(10) {
            _ if self.is_flow && self.rng.below(5) < 2 => self.flow(depth, of),
            0 | 6 if self.is_free => self.store(),
            0 => {
                let value = self.scalar(1);
                self.has_variable = true;
                St::Variable { name: "x", of: 0, at: vec![0], index: None, value }
            }
            1 => St::Null,
            2..=5 if depth > 0 => {
                let mut arms = Vec::new();
                for _ in 0..1 + self.rng.below(2) {
                    arms.push((self.condition(), self.body(depth - 1, of)));
                }
                let otherwise = match self.rng.below(2) {
                    0 => Vec::new(),
                    _ => self.body(depth - 1, of),
                };
                St::If(arms, otherwise)
            }
            _ => self.assign(of),
        });
        let list = list.collect();
        self.has_variable = had;
        list
    }

    /// Assignments without a condition to all of the outputs.
    fn reset(&mut self, of: &[usize]) -> Vec<St> {
        let mut list = Vec::new();
        for o in of {
            if self.rng.below(12) == 0 {
                continue;
            }
            let len = all(*o).len();
            let value = match self.rng.below(4) {
                0 => self.value(len),
                _ => {
                    let v: Vec<i64> = (0..len).map(|_| 2 + self.rng.below(2) as i64).collect();
                    let text: String = v.iter().map(|v| super::LOGIC.as_bytes()[*v as usize] as char).collect();
                    let quote = if len == 1 { '\'' } else { '"' };
                    Ex::new(format!("{quote}{text}{quote}"), vec![], move |_| v.clone())
                }
            };
            list.push(St::Assign { of: *o, at: (0..len).collect(), index: None, values: vec![(value, None)] });
        }
        list
    }

    /// Statements that store in variables, and assignments computed from
    /// these.
    fn stores(&mut self, of: &[usize]) -> Vec<St> {
        let one = |c: Ex, body: Vec<St>, rest: Vec<St>| St::If(vec![(c, body)], rest);
        let mut list = Vec::new();
        let count = 1 + self.rng.below(2);
        let mut body: Vec<St> = (0..count).map(|_| self.store()).collect();
        if self.is_flow && self.rng.below(2) == 0 {
            body = vec![self.around(|m| (0..count).map(|_| m.store()).collect())];
        }
        if self.rng.below(4) == 0 {
            let c = self.level();
            body = vec![one(c, body, vec![])];
        }
        if self.rng.below(5) == 0 {
            body.extend(self.body(1, of));
        }
        let c = match self.rng.below(5) {
            0 | 1 => self.level(),
            _ => self.edge(),
        };
        match self.rng.below(3) {
            0 => {
                let r = self.is(5, 3);
                let v = 2 + self.rng.below(2) as i64;
                let zero = |name, of, n: usize, text: &str| St::Variable {
                    name,
                    of,
                    at: (0..n).collect(),
                    index: None,
                    value: Ex::new(text, vec![], move |_| vec![v; n]),
                };
                let digit = super::LOGIC.as_bytes()[v as usize] as char;
                let reset = vec![
                    zero("x", 0, 1, &format!("'{digit}'")),
                    zero("z", 1, 4, &format!("(others => '{digit}')")),
                    zero("m", 2, 3, &format!("('{digit}', (others => '{digit}'))")),
                    St::Variable {
                        name: "n",
                        of: NUMBER,
                        at: vec![0],
                        index: None,
                        value: Ex::new("0", vec![], |_| vec![0]),
                    },
                ];
                list.push(St::If(vec![(r, reset), (c, body)], vec![]));
            }
            _ => list.push(one(c, body, vec![])),
        }
        for o in of {
            let at: Vec<usize> = (0..all(*o).len()).collect();
            let value = match self.rng.below(6) {
                0 => self.value(at.len()),
                _ => self.computed(at.len()),
            };
            let values = match self.rng.below(5) {
                0 => vec![(value, Some(self.level())), (self.computed(at.len()), None)],
                1 => vec![(value, Some(self.level()))],
                _ => vec![(value, None)],
            };
            let one = St::Assign { of: *o, at, index: None, values };
            let place = if self.rng.below(8) == 0 { 0 } else { list.len() };
            list.insert(place, one);
        }
        list
    }

    /// Statements without an edge.
    fn latches(&mut self, of: &[usize]) -> Vec<St> {
        let (c, body) = (self.condition(), self.body(2, of));
        let rest = match self.rng.below(3) {
            0 => self.body(1, of),
            _ => vec![],
        };
        let mut list = vec![St::If(vec![(c, body)], rest)];
        if self.rng.below(3) == 0 {
            list.insert(0, self.assign(of));
        }
        if self.rng.below(4) == 0 {
            list.extend(self.body(1, of));
        }
        list
    }

    /// The statements for some registers.
    fn registers(&mut self, of: &[usize]) -> Vec<St> {
        let r = match self.rng.below(5) {
            0 => self.is(5, 3).or(self.is(6, 2)),
            1 => self.is(5, 2),
            2 => self.is(5, 7),
            _ => self.is(5, 3),
        };
        let one = |c: Ex, body: Vec<St>, rest: Vec<St>| St::If(vec![(c, body)], rest);
        match self.rng.below(16) {
            0 | 1 => {
                let (e, body) = (self.edge(), self.body(2, of));
                vec![one(e, body, vec![])]
            }
            2..=4 => {
                let mut arms = vec![(r, self.reset(of))];
                if self.rng.below(3) == 0 {
                    arms.push((self.is(6, 3), self.reset(of)));
                }
                arms.push((self.edge(), self.body(2, of)));
                vec![St::If(arms, vec![])]
            }
            5 | 6 => {
                let (e, body) = (self.edge(), self.body(2, of));
                vec![one(e, body, vec![]), one(r, self.reset(of), vec![])]
            }
            7 => {
                // Conditions that a condition around them has asked for.
                let (s, mut e) = (self.is(6, 3), self.edge());
                if self.rng.below(2) == 0 {
                    e = self.is(7, 3).and(e);
                }
                let mut list = vec![r.clone(), s.clone(), e.clone()];
                if self.rng.below(2) == 0 {
                    list.rotate_left(1);
                }
                let both = list.into_iter().reduce(Ex::or).unwrap();
                let mut arms = vec![(r, self.reset(of)), (s, self.reset(of))];
                let mut rest = self.body(1, of);
                if self.rng.below(2) == 0 {
                    arms.push((e, std::mem::take(&mut rest)));
                }
                vec![one(both, vec![St::If(arms, rest)], vec![])]
            }
            8 => {
                let mut e = self.edge();
                if self.rng.below(2) == 0 {
                    e = self.is(7, 3).and(e);
                }
                let both = match self.rng.below(2) {
                    0 => e.or(r.clone()),
                    _ => r.clone().or(e),
                };
                let (reset, body) = (self.reset(of), self.body(2, of));
                vec![one(both, vec![one(r, reset, body)], vec![])]
            }
            9 => {
                let (e, body) = (self.edge(), self.body(2, of));
                let reset = self.reset(of);
                vec![one(r, reset, vec![one(e, body, vec![])])]
            }
            10 => {
                let (reset, e, body) = (self.reset(of), self.edge(), self.body(1, of));
                vec![one(r, reset, vec![]), one(e, body, vec![])]
            }
            11 | 12 => {
                let mut list = Vec::new();
                for _ in 0..2 {
                    let e = self.edge();
                    let body = match self.rng.below(3) {
                        0 => self.body(1, of),
                        _ => self.reset(of),
                    };
                    list.push(one(e, body, vec![]));
                }
                list
            }
            13 => {
                let mut arms = Vec::new();
                for _ in 0..2 + self.rng.below(2) {
                    arms.push((self.edge(), self.body(1, of)));
                }
                vec![St::If(arms, vec![])]
            }
            14 => {
                let (gate, reset, e, body) = (self.condition(), self.reset(of), self.edge(), self.body(1, of));
                vec![one(gate, vec![St::If(vec![(r, reset), (e, body)], vec![])], vec![])]
            }
            _ => {
                self.is_wild = true;
                let list = self.body(2, of);
                self.is_wild = false;
                list
            }
        }
    }
}

/// How a process waits.
enum Wait {
    /// It has a list or `all`, or waits last without a condition.
    Each,
    First(Option<Ex>),
    Last(Ex),
}

struct Process {
    /// A name for the count of those with items.
    form: &'static str,
    text: String,
    wait: Wait,
    on: HashSet<Scalar>,
    /// The signals whose attribute `stable` it waits for.
    stable: HashSet<Scalar>,
    body: Vec<St>,
}

/// What the statements read, the indexes of targets included.
fn reads(body: &[St], async_only: bool, out: &mut Vec<Scalar>) {
    for s in body {
        match s {
            St::Assign { index, values, .. } => {
                out.extend(index.iter().flat_map(|x| &x.reads));
                for (v, c) in values {
                    out.extend(&v.reads);
                    out.extend(c.iter().flat_map(|c| &c.reads));
                }
            }
            St::Variable { index, value, .. } => {
                out.extend(index.iter().flat_map(|x| &x.reads));
                out.extend(&value.reads);
            }
            St::If(arms, otherwise) => {
                for (c, body) in arms {
                    out.extend(&c.reads);
                    let is_edge = c.text.contains("edge") || c.text.contains("event") || c.text.contains("stable");
                    if !(async_only && is_edge && !c.text.contains(" or ")) {
                        reads(body, async_only, out);
                    }
                }
                reads(otherwise, async_only, out);
            }
            St::Null => {}
            St::Loop { pace, body, .. } => {
                out.extend(pace.reads());
                reads(body, async_only, out);
            }
            St::Jump { condition, .. } => out.extend(condition.iter().flat_map(|c| &c.reads)),
            St::Case { selector, arms, .. } => {
                out.extend(&selector.reads);
                arms.iter().for_each(|a| reads(&a.1, async_only, out));
            }
        }
    }
}

fn show(body: &[St], out: &mut String) {
    for s in body {
        match s {
            St::Assign { of, at, index, values } => {
                let name = match index {
                    Some(x) => format!("{}({})", SIGNALS[*of].0, x.text),
                    None => {
                        let same = PARTS.iter().filter(|p| p.1 == *of && p.2 == at.as_slice());
                        // One of the names of the part, the same each time.
                        let same: Vec<_> = same.collect();
                        same[values[0].0.text.len() % same.len()].0.to_owned()
                    }
                };
                let _ = write!(out, "{name} <= ");
                for (k, (v, c)) in values.iter().enumerate() {
                    let _ = write!(out, "{}{}", if k > 0 { " else " } else { "" }, v.text);
                    if let Some(c) = c {
                        let _ = write!(out, " when {}", c.text);
                    }
                }
                out.push_str(";\n");
            }
            St::Variable { name, index, value, .. } => {
                let index = index.as_ref().map_or(String::new(), |x| format!("({})", x.text));
                let _ = writeln!(out, "{name}{index} := {};", value.text);
            }
            St::If(arms, otherwise) => {
                for (k, (c, body)) in arms.iter().enumerate() {
                    let _ = writeln!(out, "{} {} then", ["if", "elsif"][k.min(1)], c.text);
                    show(body, out);
                }
                if !otherwise.is_empty() {
                    out.push_str("else\n");
                    show(otherwise, out);
                }
                out.push_str("end if;\n");
            }
            St::Null => out.push_str("null;\n"),
            s => flow::show(s, out),
        }
    }
}

/// The names of the scalars of a set.
fn listed(set: &HashSet<Scalar>) -> String {
    let mut list: Vec<Scalar> = set.iter().copied().collect();
    list.sort_unstable();
    let name = |(s, i): Scalar| match SIGNALS[s].2 {
        [] => SIGNALS[s].0.to_owned(),
        labels => format!("{}({})", SIGNALS[s].0, labels[i]),
    };
    list.into_iter().map(name).collect::<Vec<_>>().join(", ")
}

/// Where the text of the variables stands, whose initial values are made last.
const DECLARED: &str = "--variables\n";

fn process(rng: &mut Rng, is_flow: bool) -> Process {
    let clocks = match rng.below(3) {
        0 => vec![rng.below(CLOCKS.len()), rng.below(CLOCKS.len())],
        _ => vec![rng.below(CLOCKS.len())],
    };
    let is_free = rng.below(3) > 0;
    let mut m = Maker { rng, clocks, has_variable: false, is_free, is_wild: false, is_flow, loops: 0, counts: [false; flow::DEPTH], labels: Vec::new(), label: 0 };
    let outputs: &[&[usize]] = &[&[11], &[12], &[13], &[14], &[11, 13], &[12, 14], &[11, 12, 13]];
    let of = outputs[m.rng.below(outputs.len())];
    let form = m.rng.below(16);
    let mut out = Process {
        form: "",
        text: String::new(),
        wait: Wait::Each,
        on: HashSet::new(),
        stable: HashSet::new(),
        body: Vec::new(),
    };
    let mut text = String::new();
    let declared = format!("{DECLARED}begin\n");
    let start = format!("process\n{declared}");
    if form == 0 {
        // A concurrent assignment.
        m.is_free = false;
        let o = of[0];
        let len = all(o).len();
        let mut values = Vec::new();
        for _ in 0..m.rng.below(3) {
            values.push((m.value(len), Some(m.level())));
        }
        let last = if m.rng.below(3) == 0 { m.level() } else { m.edge() };
        values.push((m.value(len), Some(last)));
        if m.rng.below(8) == 0 {
            values.push((m.value(len), None));
        }
        out.form = "assignment";
        let at = (0..len).collect();
        out.body = vec![St::Assign { of: o, at, index: None, values }];
        if is_flow {
            out.body = vec![m.selected(&[o])];
        }
        let mut on = Vec::new();
        reads(&out.body, false, &mut on);
        out.on = on.into_iter().collect();
        show(&out.body, &mut text);
        out.text = format!("p : {text}");
        return out;
    }
    if form < 10 {
        out.body = match m.rng.below(6) {
            _ if is_flow && m.rng.below(4) == 0 => m.combinational(of),
            0 | 1 if m.is_free => m.stores(of),
            2 | 3 => m.latches(of),
            _ => m.registers(of),
        };
        // An assignment that needs no edge, to an output of its own.
        if let (0, false) = (m.rng.below(4), of.contains(&13)) {
            let value = m.scalar(1);
            let one = St::Assign { of: 13, at: vec![0], index: None, values: vec![(value, None)] };
            let at = m.rng.below(out.body.len() + 1);
            out.body.insert(at, one);
        }
        let mut on = Vec::new();
        let is_all = form < 3;
        reads(&out.body, !is_all, &mut on);
        out.on = on.into_iter().collect();
        if !is_all && m.rng.below(6) == 0 {
            // One is missing.
            let mut list: Vec<Scalar> = out.on.iter().copied().collect();
            list.sort_unstable();
            if list.len() > 1 {
                out.on.remove(&list[m.rng.below(list.len())]);
            }
        }
        show(&out.body, &mut text);
        let list = listed(&out.on);
        out.text = match form {
            _ if out.on.is_empty() => return process(rng, is_flow),
            0..3 => format!("p : process (all)\n{declared}{text}end process;\n"),
            3..8 => format!("p : process ({list})\n{declared}{text}end process;\n"),
            8 => format!("p : {start}{text}wait on {list};\nend process;\n"),
            _ => format!("p : {start}wait on {list};\n{text}end process;\n"),
        };
        out.form = ["all", "list", "wait last", "wait first"][match form {
            0..3 => 0,
            3..8 => 1,
            8 => 2,
            _ => 3,
        }];
        if form == 9 {
            out.wait = Wait::First(None);
        }
        return out;
    }
    // A wait statement with a condition.
    let mut condition = match m.rng.below(5) {
        0 | 1 => m.edge(),
        2 => match m.rng.below(2) {
            0 => m.is(5, 3).or(m.is(6, 3)).or(m.edge()),
            _ => m.is(5, 3).or(m.edge()),
        },
        _ => {
            // A level of a signal that is the only one waited for.
            m.clocks = vec![0];
            let v = 2 + m.rng.below(2) as i64;
            m.is(0, v)
        }
    };
    if m.rng.below(4) == 0 {
        condition = condition.and(m.level());
    }
    let is_first = form < 14;
    out.body = match condition.text.starts_with("(r") {
        true => {
            let (reset, body) = (m.reset(of), m.body(1, of));
            let mut arms = vec![(m.is(5, 3), reset)];
            if condition.text.contains("s = '1'") {
                arms.insert(m.rng.below(2), (m.is(6, 3), m.reset(of)));
            }
            vec![St::If(arms, body)]
        }
        false if is_first => m.body(2, of),
        false => match m.rng.below(3) {
            0 => m.body(1, of),
            _ => {
                let (e, body) = (m.edge(), m.body(1, of));
                vec![St::If(vec![(e, body)], vec![])]
            }
        },
    };
    out.on = condition.reads.iter().copied().collect();
    out.stable = condition.stable.iter().copied().collect();
    let mut on = String::new();
    if m.rng.below(3) == 0 {
        // With a list the condition adds no signal.
        out.stable.clear();
        if m.rng.below(2) == 0 {
            out.on.retain(|s| CLOCKS.iter().any(|c| c.1 == *s));
        }
        on = format!("on {} ", listed(&out.on));
    }
    show(&out.body, &mut text);
    let wait = format!("wait {on}until {};\n", condition.text);
    (out.form, out.text, out.wait) = match is_first {
        true => ("until first", format!("p : {start}{wait}{text}end process;\n"), Wait::First(Some(condition))),
        false => ("until last", format!("p : {start}{text}{wait}end process;\n"), Wait::Last(condition)),
    };
    out
}

/// Execute the statements; `drives` gets what they assign.
fn run(body: &[St], now: &mut Now, drives: &mut [Vec<i64>]) -> Flow {
    for s in body {
        match s {
            St::Null => {}
            St::Loop { .. } | St::Jump { .. } | St::Case { .. } => match flow::run(s, now, drives) {
                Flow::Falls => {}
                to => return to,
            },
            St::Variable { of, at, index, value, .. } => {
                let v = (value.value)(now);
                let at = match index {
                    Some(i) => (i.value)(now).into_iter().map(|i| i as usize).collect(),
                    None => at.clone(),
                };
                assert_eq!(at.len(), v.len());
                at.into_iter().zip(v).for_each(|(i, v)| now.variables[*of][i] = v);
            }
            St::If(arms, otherwise) => {
                let arm = arms.iter().find(|a| a.0.holds(now));
                match run(arm.map_or(otherwise, |a| &a.1), now, drives) {
                    Flow::Falls => {}
                    to => return to,
                }
            }
            St::Assign { of, at, index, values } => {
                let chosen = values.iter().find(|v| v.1.as_ref().is_none_or(|c| c.holds(now)));
                let Some((value, _)) = chosen else { continue };
                let v = (value.value)(now);
                let at = match index {
                    Some(i) => (i.value)(now).into_iter().map(|i| i as usize).collect(),
                    None => at.clone(),
                };
                assert_eq!(at.len(), v.len());
                at.into_iter().zip(v).for_each(|(i, v)| drives[*of][i] = v);
            }
        }
    }
    Flow::Falls
}

impl Now {
    fn new(outputs: &[Vec<i64>]) -> Self {
        let mut values: Vec<Vec<i64>> = SIGNALS.iter().map(|s| vec![0; s.2.len().max(1)]).collect();
        for (i, o) in outputs.iter().enumerate() {
            values[INPUTS + i].clone_from(o);
        }
        Self {
            last: values.clone(),
            values,
            events: HashSet::new(),
            before: HashSet::new(),
            variables: VARIABLES.iter().map(|v| vec![0; v.2]).collect(),
            loops: vec![0; 2 * flow::DEPTH],
        }
    }

    /// Begin a cycle with these values of the signals.
    fn next(&mut self, values: Vec<Vec<i64>>) {
        self.before = std::mem::take(&mut self.events);
        for (s, new) in values.into_iter().enumerate() {
            for (i, v) in new.into_iter().enumerate() {
                if self.values[s][i] != v {
                    self.last[s][i] = self.values[s][i];
                    self.values[s][i] = v;
                    self.events.insert((s, i));
                }
            }
        }
    }

    /// Whether `stable` of the scalar has an event: it is FALSE in the cycles
    /// of an event (LRM 14.7.4).
    fn is_changed(&self, s: &Scalar) -> bool {
        self.events.contains(s) != self.before.contains(s)
    }
}

/// The scalars of signals that `x` reads (LRM 10.2): of a name with an index
/// that is not static all elements that the index selects from.
fn scalars_of(w: &WordUnit, d: &design::DesignUnit, x: ExprId, signals: &HashMap<ObjectId, usize>, out: &mut HashSet<Scalar>) {
    scalars_below(w, d, x, signals, &mut HashSet::new(), out);
}

/// The same without the expressions `seen`, which several can use.
fn scalars_below(
    w: &WordUnit,
    d: &design::DesignUnit,
    x: ExprId,
    signals: &HashMap<ObjectId, usize>,
    seen: &mut HashSet<ExprId>,
    out: &mut HashSet<Scalar>,
) {
    if !seen.insert(x) {
        return;
    }
    use design::ExprKind as K;
    let kind = |x: ExprId| &w.exprs[x.index()].kind;
    let range = |x: ExprId| static_range(d, w, w.exprs[x.index()].ty).map(|r| values(&r));
    let place = |s: usize, i: i64| SIGNALS[s].2.iter().position(|l| *l == i).unwrap();
    match kind(x) {
        ExprKind::Design(K::Object(o)) => {
            if let Some(s) = signals.get(o) {
                out.extend(all(*s));
            }
        }
        ExprKind::Design(K::Index { prefix, indexes }) => {
            let of = match kind(*prefix) {
                ExprKind::Design(K::Object(o)) => signals.get(o),
                _ => None,
            };
            match (of, kind(indexes[0])) {
                (Some(s), ExprKind::Design(K::Value(Value::Integer(i)))) => {
                    out.insert((*s, place(*s, *i)));
                }
                _ => {
                    scalars_below(w, d, *prefix, signals, seen, out);
                    scalars_below(w, d, indexes[0], signals, seen, out);
                }
            }
        }
        ExprKind::Design(K::Slice { prefix, .. }) => match kind(*prefix) {
            ExprKind::Design(K::Object(o)) if signals.contains_key(o) => {
                let s = signals[o];
                out.extend(range(x).unwrap().into_iter().map(|i| (s, place(s, i))));
            }
            _ => scalars_below(w, d, *prefix, signals, seen, out),
        },
        k => {
            let mut below = Vec::new();
            k.operands(&mut below);
            below.iter().for_each(|b| scalars_below(w, d, *b, signals, seen, out));
        }
    }
}

/// The states that `list` read.
fn states_of(w: &WordUnit, list: &[ExprId]) -> HashSet<usize> {
    let (mut out, mut seen) = (HashSet::new(), HashSet::new());
    let mut todo = list.to_vec();
    while let Some(x) = todo.pop() {
        if seen.insert(x) {
            match &w.exprs[x.index()].kind {
                ExprKind::State(s) => {
                    out.insert(s.index());
                }
                k => k.operands(&mut todo),
            }
        }
    }
    out
}

/// The defining process of an item.
struct Defined<'a> {
    item: &'a Item,
    inputs: HashSet<Scalar>,
    /// The states among them.
    states: HashSet<usize>,
    stored: Option<V>,
}

/// The items of a process with edges drive in every cycle what the process
/// does, for any events and all nine values on clocks, resets and enables
/// (WS-2, WS-7, WS-8). Those without an edge whose items have settled values are
/// repeated until nothing changes (WS-5). `WORD_SEED`, `WORD_REGISTERS` and `WORD_CYCLES` run others.
#[test]
fn registers_change_when_their_source_does() {
    let count = number("WORD_REGISTERS", if cfg!(debug_assertions) { 150 } else { 1500 });
    let (forms, latches, stores, edges) = compare(count, Kind::Plain);
    // Each form gives registers, and so do most processes.
    let items: usize = forms.values().map(|f| f.0).sum();
    assert!(forms.len() == 7 && forms.values().all(|f| f.0 > 0), "{forms:?}");
    assert!(latches as u64 * 20 > count && stores as u64 * 50 > count);
    assert!(items as u64 * 4 > count && edges > items, "{items} of {count} have items");
}

/// How many processes of each form have items, and how many there are.
type Forms = BTreeMap<&'static str, (usize, usize)>;

/// Simulate `count` processes and their items. Gives the forms, and the number
/// of latches, states and edges.
/// What the processes have besides assignments and if statements.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    /// Loops and case statements.
    Flow,
    /// These and calls.
    Calls,
}

fn compare(count: u64, kind: Kind) -> (Forms, usize, usize, usize) {
    let is_flow = kind != Kind::Plain;
    let cycles = number("WORD_CYCLES", 60);
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0007);
    let inputs: Vec<u64> = (0..count).collect();
    let (latches, stores) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let results = pool::map(&inputs, |i| format!("process {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let p = process(&mut rng, is_flow);
        let mut text = String::new();
        let mut start: Vec<Vec<i64>> = Vec::new();
        let mut given = HashSet::new();
        let mut is_inout = false;
        for (k, (name, mark, labels, _)) in SIGNALS.iter().enumerate() {
            let mut init = String::new();
            if k >= INPUTS {
                let mut v = vec![0; labels.len().max(1)];
                if rng.below(2) == 0 {
                    v = v.iter().map(|_| rng.below(9) as i64).collect();
                    let list: Vec<String> =
                        v.iter().map(|v| format!("'{}'", super::LOGIC.as_bytes()[*v as usize] as char)).collect();
                    let list = list.join(", ");
                    init = if labels.is_empty() { format!(" := {list}") } else { format!(" := ({list})") };
                    given.insert(k);
                }
                start.push(v);
            }
            if k == PORT {
                let mode = MODES[rng.below(3)];
                is_inout = mode == "inout";
                text = format!(
                    "library ieee; use ieee.std_logic_1164.all;\n\
                     entity top is port ({name} : {mode} {mark}{init}); end entity;\n\
                     architecture rtl of top is\n{PAIR}{text}"
                );
                continue;
            }
            let _ = writeln!(text, "signal {name} : {mark}{init};");
        }
        let mut variables: Vec<Vec<i64>> = VARIABLES.iter().map(|v| vec![0; v.2]).collect();
        let mut declared = String::new();
        for (k, (name, mark, len)) in VARIABLES.iter().enumerate() {
            let mut init = String::new();
            if rng.below(2) == 0 {
                let v: Vec<i64> = (0..*len).map(|_| rng.below(if k == NUMBER { 4 } else { 9 }) as i64).collect();
                let c = |i: usize| super::LOGIC.as_bytes()[v[i] as usize] as char;
                init = match k {
                    0 => format!(" := '{}'", c(0)),
                    1 => format!(" := \"{}{}{}{}\"", c(0), c(1), c(2), c(3)),
                    2 => format!(" := ('{}', \"{}{}\")", c(0), c(1), c(2)),
                    _ => format!(" := {}", v[0]),
                };
                variables[k] = v;
            }
            let _ = writeln!(declared, "variable {name} : {mark}{init};");
        }
        if is_flow {
            declared.push_str(&flow::declared());
        }
        declared.push_str("alias za : std_logic_vector(0 to 3) is z;\n");
        let mut own = p.text.replace(DECLARED, &declared);
        if kind == Kind::Calls && own.starts_with("p : process") {
            let (mut before, mut decls) = (String::new(), String::from(calls::TYPES));
            show(&p.body, &mut before);
            let after = calls::Outline { rng: &mut rng, count: 0 }.show(&p.body, &mut decls);
            own = own.replacen(&before, &after, 1).replacen("begin\n", &format!("{decls}begin\n"), 1);
        } else if is_flow && rng.below(3) == 0 {
            let (mut before, mut after) = (String::new(), String::new());
            show(&p.body, &mut before);
            if flow::unrolled(&p.body, &mut Now::new(&[]), &mut after) && own.starts_with("p : process") {
                own = own.replacen(&before, &after, 1);
            }
        }
        let _ = writeln!(text, "{ALIASES}begin\n{own}end architecture;");
        let s = r.load(&[("t.vhd", "work", &text)]);
        let report = s.word(&ElabRequest::new("work", "top"), WordLimits::default()).unwrap();
        for (_, d) in &report.diagnostics {
            assert!(d.severity != Severity::Error, "{}\n{text}", d.message);
        }
        check_report(&report);
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let list = match &w.processes[0].outcome {
            Outcome::Items(list) => list,
            Outcome::Refused(r) => {
                return (p.form, Some(w.refusals[r.index()].reason.word()), 0, 0);
            }
        };
        let shown = || format!("{text}\n{}", dump::word(&report));
        let objects = (0..).map(ObjectId).zip(&d.unit.objects);
        let signals: HashMap<ObjectId, usize> = objects
            .filter_map(|(i, o)| Some((i, SIGNALS.iter().position(|s| s.0 == o.name.as_str())?)))
            .collect();
        let mut defined: Vec<Defined<'_>> = Vec::new();
        for item in list.iter().map(|i| &w.items[i.index()]) {
            let mut of = Vec::new();
            let mut stored = None;
            match &item.kind {
                ItemKind::Assign { data } => of.push(*data),
                ItemKind::Tristate { enable, data, .. } => of.extend([*enable, *data]),
                ItemKind::Register { asynchronous, clocks, initial } => {
                    of.extend(asynchronous.iter().flat_map(|a| [a.condition, a.value]));
                    of.extend(clocks.iter().map(|c| c.edge.clock));
                    stored = Some(super::from_value(&initial.value));
                }
                ItemKind::Latch { enable, data, initial } => {
                    of.extend([*enable, *data]);
                    stored = Some(super::from_value(&initial.value));
                }
            }
            if let Start::Wait(on) = &item.start {
                of.clone_from(on);
            }
            let mut inputs = HashSet::new();
            of.iter().for_each(|x| scalars_of(w, d, *x, &signals, &mut inputs));
            let states = if let Start::Wait(_) = &item.start { HashSet::new() } else { states_of(w, &of) };
            defined.push(Defined { item, inputs, states, stored });
        }
        // The states as signals: what they have, what is driven, and events.
        let mut states: Vec<V> = Vec::new();
        for p in &defined {
            if let Driven::State(_) = p.item.target.of {
                states.push(p.stored.clone().unwrap());
            }
        }
        let mut next_states = states.clone();
        let mut changed: HashSet<usize> = HashSet::new();

        // Two simulations with the same inputs, each with its own drivers.
        let mut source = Now::new(&start);
        source.variables = variables;
        let mut words = Now::new(&start);
        let mut drives = source.values.clone();
        let mut driven = source.values.clone();
        let mut edges = 0;
        let mut outside = None;
        for cycle in 0..=cycles {
            let runs = match (&p.wait, cycle) {
                (Wait::First(_), 0) => false,
                (_, 0) => true,
                _ => {
                    let resumes = p.on.iter().any(|s| source.events.contains(s))
                        || p.stable.iter().any(|s| source.is_changed(s));
                    let holds = match &p.wait {
                        Wait::First(Some(c)) | Wait::Last(c) => c.holds(&source),
                        _ => true,
                    };
                    resumes && holds
                }
            };
            if runs && run(&p.body, &mut source, &mut drives) == Flow::Error {
                // The source ends here.
                break;
            }
            // The items have the values of the source with its statements
            // repeated, where it reads a variable before it assigns it (WS-2).
            let is_settled = !w.processes[0].early.is_empty();
            for further in 0.. {
                let before = (source.variables.clone(), drives.clone());
                if !runs || !is_settled {
                    break;
                }
                assert!(run(&p.body, &mut source, &mut drives) != Flow::Error, "an error: {}", shown());
                if before == (source.variables.clone(), drives.clone()) {
                    break;
                }
                assert!(further < 64, "it does not settle: {}", shown());
            }
            let seen: HashMap<ObjectId, V> = (signals.iter())
                .map(|(o, s)| {
                    let v = &words.values[*s];
                    let v = match SIGNALS[*s].2 {
                        [] => V::Int(v[0]),
                        _ => super::from_ints(v.iter().copied()),
                    };
                    (*o, v)
                })
                .collect();
            for p in &mut defined {
                let is_late = matches!(p.item.start, Start::Wait(_));
                let runs = match cycle {
                    0 => !is_late,
                    _ => {
                        p.inputs.iter().any(|s| words.events.contains(s))
                            || p.states.iter().any(|s| changed.contains(s))
                    }
                };
                if !runs {
                    continue;
                }
                let of = Eval { d, w, signals: &seen, known: RefCell::default(), hold: p.stored.clone(), states: &states };
                let value = |x: ExprId| of.expr(x).unwrap_or_else(|| panic!("an error: {}", shown()));
                let value = match &p.item.kind {
                    ItemKind::Assign { .. } | ItemKind::Tristate { .. } => {
                        of.given(p.item).unwrap_or_else(|| panic!("an error: {}", shown()))
                    }
                    ItemKind::Register { asynchronous, clocks, .. } => {
                        let arm = asynchronous.iter().find(|a| value(a.condition).int() == 1);
                        let clock = clocks.iter().find(|c| {
                            let mut at = HashSet::new();
                            scalars_of(w, d, c.edge.clock, &signals, &mut at);
                            assert_eq!(at.len(), 1);
                            let at = at.into_iter().next().unwrap();
                            words.events.contains(&at)
                                && c.edge.from.contains(&words.last[at.0][at.1])
                                && c.edge.to.contains(&words.values[at.0][at.1])
                        });
                        edges += usize::from(arm.is_none() && clock.is_some());
                        let v = match (arm, clock) {
                            (Some(a), _) => value(a.value),
                            (_, Some(c)) => value(c.data),
                            _ => p.stored.clone().unwrap(),
                        };
                        p.stored = Some(v.clone());
                        v
                    }
                    ItemKind::Latch { enable, data, .. } => {
                        if value(*enable).int() == 1 {
                            p.stored = Some(value(*data));
                        }
                        p.stored.clone().unwrap()
                    }
                };
                if let Driven::State(s) = p.item.target.of {
                    next_states[s.index()] = value;
                    continue;
                }
                let mut names = HashMap::new();
                of.driven(p.item, &value, &mut names);
                for (name, v) in names {
                    let (name, label) = match name.split_once('(') {
                        Some((n, l)) => (n, Some(l.trim_end_matches(')').parse::<i64>().unwrap())),
                        None => (name.as_str(), None),
                    };
                    let s = SIGNALS.iter().position(|s| s.0 == name).unwrap();
                    let i = label.map_or(0, |l| SIGNALS[s].2.iter().position(|x| *x == l).unwrap());
                    driven[s][i] = v;
                }
            }
            assert!(
                drives[INPUTS..] == driven[INPUTS..],
                "cycle {cycle}: the source drives {:?} and the items {:?}, from {:?}, events {:?}\n{}",
                &drives[INPUTS..],
                &driven[INPUTS..],
                source.values,
                source.events,
                shown()
            );
            // The next cycle: a delta cycle, or one with changes of inputs.
            for (s, (_, _, _, count)) in SIGNALS.iter().enumerate().take(INPUTS) {
                for i in 0..drives[s].len() {
                    let often = if CLOCKS.iter().any(|c| c.1 == (s, i)) { 2 } else { 5 };
                    if rng.below(often) == 0 {
                        let v = match (rng.below(4), count) {
                            (0, _) | (_, 4) => rng.below(*count as usize) as i64,
                            (_, 9) => 2 + rng.below(2) as i64,
                            _ => rng.below(2) as i64,
                        };
                        drives[s][i] = v;
                        driven[s][i] = v;
                    }
                }
            }
            let (mut of_source, mut of_words) = (drives.clone(), driven.clone());
            // The actual of a port of mode `inout` can have a value that others
            // decide, and the port has it then (LRM 14.7.3.3).
            if is_inout {
                if rng.below(3) == 0 {
                    outside = (rng.below(2) == 0).then(|| rng.below(9) as i64);
                }
                if let Some(v) = outside {
                    of_source[PORT][0] = v;
                    of_words[PORT][0] = v;
                }
            }
            source.next(of_source);
            words.next(of_words);
            changed = (0..states.len()).filter(|i| states[*i] != next_states[*i]).collect();
            states.clone_from(&next_states);
        }
        let is_register = |i: &&Item| matches!(i.kind, ItemKind::Register { .. });
        let registers = defined.iter().map(|d| d.item).filter(is_register).count();
        let is_latch = |i: &&Item| matches!(i.kind, ItemKind::Latch { .. });
        latches.fetch_add(defined.iter().map(|d| d.item).filter(is_latch).count(), Relaxed);
        stores.fetch_add(states.len(), Relaxed);
        (p.form, None, registers, edges)
    });
    let mut forms = Forms::new();
    let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut registers, mut edges) = (0, 0);
    for (form, reason, r, e) in &results {
        let of = forms.entry(form).or_default();
        of.1 += 1;
        match reason {
            None => of.0 += 1,
            Some(r) => *reasons.entry(r).or_default() += 1,
        }
        registers += r;
        edges += e;
    }
    let (latches, stores) = (latches.into_inner(), stores.into_inner());
    println!("{latches} latches, {stores} states, {registers} registers, {edges} edges, processes with items {forms:?}, refused {reasons:?}");
    (forms, latches, stores, edges)
}
