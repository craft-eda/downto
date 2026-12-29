//! Loops, jumps, case statements and selected assignments for the processes
//! of [`super`], with their model (WS-9): a loop is executed iteration by
//! iteration (LRM 10.10 to 10.12), and a case statement compares its selector
//! with each choice (LRM 10.9).
use super::{Ex, Kind, Maker, Now, NUMBER, PARTS, SIGNALS, STORES, St, all, compare};
use crate::word::{LOGIC, MATCH, logic, number, table};
use std::rc::Rc;
use std::fmt::Write as _;

/// The most loops in each other.
pub const DEPTH: usize = 3;

/// Where the execution goes on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Falls,
    /// The loops are named by their depth.
    Next(usize),
    Exit(usize),
    /// The execution is an error.
    Error,
}

type Range = Rc<dyn Fn(&Now) -> Vec<i64>>;

/// What decides about the iterations of a loop.
pub enum Pace {
    For { text: String, values: Range, reads: Vec<super::Scalar> },
    /// While a counter is less than a number, and a condition holds.
    While(i64, Option<Ex>),
    /// Until an exit statement finds the counter at a number.
    Bare(i64),
}

impl Pace {
    pub fn reads(&self) -> Vec<super::Scalar> {
        match self {
            Pace::For { reads, .. } => reads.clone(),
            Pace::While(_, Some(c)) => c.reads.clone(),
            _ => Vec::new(),
        }
    }
}

/// Whether a value of the selector is chosen.
type Matches = Rc<dyn Fn(&[i64]) -> bool>;

/// The value of an integer at some point of an execution.
type Number = Rc<dyn Fn(&Now) -> i64>;

/// The choices of an alternative, with what they are chosen for.
pub struct Choices {
    pub text: String,
    is: Matches,
}

fn letter(v: i64) -> char {
    LOGIC.as_bytes()[v as usize] as char
}

/// The variables and constants that the statements use.
pub fn declared() -> String {
    let mut out = String::from(
        "constant tab : std_logic_vector(0 to 3) := \"01H0\";\n\
         type order is array (0 to 3) of integer range 0 to 3;\n\
         constant ord : order := (2, 0, 3, 1);\n",
    );
    for k in 0..DEPTH {
        let _ = writeln!(out, "variable w{k} : integer;\nvariable f_exit{k}, f_next{k} : boolean;");
    }
    out
}

impl Maker<'_> {
    /// The value from 0 to 3 of one of the loops.
    fn step(&mut self) -> (String, Number) {
        let k = match self.rng.below(3) {
            0 => self.rng.below(self.loops),
            _ => self.loops - 1,
        };
        match self.counts[k] {
            true => (format!("(w{k} - 1)"), Rc::new(move |n| n.loops[DEPTH + k] - 1)),
            false => (format!("j{k}"), Rc::new(move |n| n.loops[k])),
        }
    }

    /// An index from 0 to 3 computed from one of the loops.
    fn index(&mut self) -> (String, Number) {
        let (text, f) = self.step();
        match self.rng.below(8) {
            0 => (format!("3 - {text}"), Rc::new(move |n| 3 - f(n))),
            1 => (format!("({text} + 1) mod 4"), Rc::new(move |n| (f(n) + 1) % 4)),
            2 => (format!("ord({text})"), Rc::new(move |n| [2, 0, 3, 1][f(n) as usize])),
            3 => (format!("{text} * 3 / 2 rem 4"), Rc::new(move |n| f(n) * 3 / 2 % 4)),
            _ => (text, f),
        }
    }

    pub fn element(&mut self) -> Ex {
        let (text, f) = self.index();
        match self.rng.below(8) {
            0 => Ex::new(format!("y1({text})"), all(12), move |n| vec![n.values[12][f(n) as usize]]),
            1 => Ex::new(format!("y0({text})"), all(11), move |n| vec![n.values[11][3 - f(n) as usize]]),
            2 => Ex::new(format!("tab({text})"), vec![], move |n| vec![[2, 3, 7, 2][f(n) as usize]]),
            3 => Ex::new(format!("v(({text}) mod 2)"), all(4), move |n| vec![n.values[4][f(n) as usize % 2]]),
            4 | 5 if self.is_free => {
                Ex::new(format!("z({text})"), vec![], move |n| vec![n.variables[1][3 - f(n) as usize]])
            }
            _ => Ex::new(format!("d({text})"), all(9), move |n| vec![n.values[9][3 - f(n) as usize]]),
        }
    }

    /// A condition that a loop has a part in.
    pub fn at_loop(&mut self) -> Ex {
        let k = self.rng.below(4) as i64;
        match self.rng.below(8) {
            0 => {
                let (text, f) = self.step();
                Ex::new(format!("{text} = {k}"), vec![], move |n| vec![i64::from(f(n) == k)])
            }
            1 => {
                let (text, f) = self.step();
                Ex::new(format!("{text} < i"), all(10), move |n| vec![i64::from(f(n) < n.values[10][0])])
            }
            2 | 3 => {
                let (text, f) = self.index();
                Ex::new(format!("i = {text}"), all(10), move |n| vec![i64::from(n.values[10][0] == f(n))])
            }
            4 => {
                let (text, f) = self.step();
                let own = Ex::new(format!("{text} >= {k}"), vec![], move |n| vec![i64::from(f(n) >= k)]);
                match self.rng.below(2) {
                    0 => own.and(self.level()),
                    _ => self.level().or(own),
                }
            }
            _ => {
                let (x, v) = (self.element(), 2 + self.rng.below(2) as i64);
                let f = x.value.clone();
                Ex::new(format!("{} = '{}'", x.text, letter(v)), x.reads, move |n| vec![i64::from(f(n)[0] == v)])
            }
        }
    }

    /// The index of two elements in a row, `low` of which has the lower index,
    /// for an array with a descending range or not.
    fn pair(&mut self, is_down: bool) -> Ex {
        let (text, f) = self.step();
        let (low, high) = (format!("{text} mod 3"), format!("{text} mod 3 + 1"));
        match is_down {
            true => Ex::new(format!("{high} downto {low}"), vec![], move |n| {
                let i = f(n) % 3;
                vec![3 - i - 1, 3 - i]
            }),
            false => Ex::new(format!("{low} to {high}"), vec![], move |n| {
                let i = f(n) % 3;
                vec![i, i + 1]
            }),
        }
    }

    fn one(&mut self, is_down: bool) -> Ex {
        let (text, f) = self.index();
        Ex::new(text, vec![], move |n| vec![if is_down { 3 - f(n) } else { f(n) }])
    }

    pub fn store_element(&mut self) -> St {
        let at = vec![0, 1, 2, 3];
        match self.rng.below(7) {
            0 => {
                let (text, f) = self.index();
                let value = Ex::new(text, vec![], move |n| vec![f(n)]);
                St::Variable { name: "n", of: NUMBER, at: vec![0], index: None, value }
            }
            1 => {
                let x = self.element();
                let f = x.value;
                let value = Ex::new(format!("(x and {})", x.text), x.reads, move |n| {
                    vec![logic(super::AND[n.variables[0][0] as usize].as_bytes()[f(n)[0] as usize])]
                });
                St::Variable { name: "x", of: 0, at: vec![0], index: None, value }
            }
            2 => St::Variable { name: "z", of: 1, at, index: Some(self.pair(true)), value: self.value(2) },
            _ => St::Variable { name: "z", of: 1, at, index: Some(self.one(true)), value: self.scalar(1) },
        }
    }

    pub fn assign_element(&mut self, of: &[usize]) -> St {
        let o = of[self.rng.below(of.len())];
        let len = all(o).len();
        let is_pair = self.rng.below(4) == 0;
        let (index, count) = match (len, is_pair) {
            (1, _) => (None, 1),
            (_, true) => (Some(self.pair(o == 11)), 2),
            _ => (Some(self.one(o == 11)), 1),
        };
        let mut values = vec![(self.value(count), None)];
        if self.rng.below(5) == 0 {
            values[0].1 = Some(self.condition());
        }
        St::Assign { of: o, at: (0..len).collect(), index, values }
    }

    /// The selector of a case statement, with its alternatives.
    fn cases(&mut self) -> (bool, Ex, Vec<Choices>) {
        let kind = self.rng.below(10);
        let mut matching = self.rng.below(2) == 0;
        let is = |f: Matches, text: String| Choices { text, is: f };
        let arms = 1 + self.rng.below(3);
        if kind < 3 {
            // An integer or a type with two values.
            let (x, count): (Ex, i64) = match (kind, self.rng.below(3)) {
                (0, _) if self.loops > 0 => {
                    let (text, f) = self.step();
                    (Ex::new(text, vec![], move |n| vec![f(n)]), 4)
                }
                (1, 0) => (Ex::new("b", all(2), |n| n.values[2].clone()), 2),
                (1, 1) => (Ex::new("t", all(3), |n| n.values[3].clone()), 2),
                _ if self.is_free && self.rng.below(2) == 0 => {
                    (Ex::new("n", vec![], |n| n.variables[NUMBER].clone()), 4)
                }
                _ => (Ex::new("i", all(10), |n| n.values[10].clone()), 4),
            };
            matching &= x.text == "b";
            let show = |v: i64| match x.text.as_str() {
                "b" => format!("'{v}'"),
                "t" => format!("{}", v == 1),
                _ => v.to_string(),
            };
            let mut left: Vec<i64> = (0..count).collect();
            let mut out = Vec::new();
            for _ in 0..arms {
                if left.is_empty() {
                    break;
                }
                let first = left.remove(self.rng.below(left.len()));
                let mut own = vec![first];
                let mut text = show(first);
                if left.contains(&(first + 1)) && self.rng.below(3) == 0 {
                    left.retain(|v| *v != first + 1);
                    own.push(first + 1);
                    text = match self.rng.below(3) {
                        0 => format!("{} | {}", show(first + 1), show(first)),
                        1 => format!("{} to {}", show(first), show(first + 1)),
                        _ => format!("{} downto {}", show(first + 1), show(first)),
                    };
                }
                if self.rng.below(12) == 0 && count == 4 {
                    // A null range has no value.
                    text += " | 3 to 1";
                }
                out.push(is(Rc::new(move |v| own.contains(&v[0])), text));
            }
            // The subtype of an expression has all values of the type.
            let is_name = matches!(x.text.as_str(), "b" | "t" | "i" | "n");
            if !left.is_empty() || !is_name || self.rng.below(4) == 0 {
                out.push(is(Rc::new(|_| true), "others".into()));
            }
            // In a matching case statement a choice covers the same.
            return (matching, x, out);
        }
        let x = match self.rng.below(8) {
            0 | 1 => Ex::new("v", all(4), |n| n.values[4].clone()),
            2 => Ex::new("d(2 downto 1)", vec![(9, 1), (9, 2)], |n| n.values[9][1..3].to_vec()),
            3 => Ex::new("d", all(9), |n| n.values[9].clone()),
            4 if self.is_free => Ex::new("z", vec![], |n| n.variables[1].clone()),
            5 if self.is_free => Ex::new("m.f", vec![], |n| n.variables[2][1..].to_vec()),
            6 if self.loops > 0 => self.element(),
            _ => {
                let s = [5, 7, 8][self.rng.below(3)];
                Ex::new(SIGNALS[s].0, vec![(s, 0)], move |n| n.values[s].clone())
            }
        };
        let len = match x.text.as_str() {
            "v" | "m.f" | "d(2 downto 1)" => 2,
            "d" | "z" => 4,
            _ => 1,
        };
        let quote = if len == 1 { '\'' } else { '"' };
        // Whether two choices have a value in common.
        let meets = move |a: &[i64], b: &[i64]| match matching {
            false => a == b,
            true => a.iter().zip(b).all(|(a, b)| *a == 8 || *b == 8 || a % 4 == b % 4),
        };
        let mut all: Vec<Vec<i64>> = Vec::new();
        let mut out = Vec::new();
        for _ in 0..arms {
            let mut own: Vec<Vec<i64>> = Vec::new();
            for _ in 0..1 + self.rng.below(2) {
                let digit = |m: &mut Self| match (matching, m.rng.below(8)) {
                    (true, 0..=2) => 8,
                    (true, 3) => 6 + m.rng.below(2) as i64,
                    (false, 0) => m.rng.below(9) as i64,
                    _ => 2 + m.rng.below(2) as i64,
                };
                let c: Vec<i64> = (0..len).map(|_| digit(self)).collect();
                if !all.iter().any(|a| meets(a, &c)) {
                    all.push(c.clone());
                    own.push(c);
                }
            }
            if own.is_empty() {
                continue;
            }
            let text = own.iter().map(|c| {
                let c: String = c.iter().map(|v| letter(*v)).collect();
                format!("{quote}{c}{quote}")
            });
            let text = text.collect::<Vec<_>>().join(" | ");
            let is_one = move |v: &[i64], c: &[i64]| match matching {
                false => v == c,
                true => v.iter().zip(c).all(|(v, c)| table(&MATCH, *v, *c) == logic(b'1')),
            };
            out.push(is(Rc::new(move |v| own.iter().any(|c| is_one(v, c))), text));
        }
        out.push(is(Rc::new(|_| true), "others".into()));
        (matching, x, out)
    }

    /// A selected assignment to one of the outputs or to a variable.
    pub fn selected(&mut self, of: &[usize]) -> St {
        let (matching, selector, choices) = self.cases();
        let to_variable = self.is_free && self.rng.below(3) == 0;
        let (name, o, at) = match to_variable {
            true => {
                let parts: Vec<_> = STORES.iter().filter(|p| p.0 != "m").collect();
                *parts[self.rng.below(parts.len())]
            }
            false => {
                let parts: Vec<_> = PARTS.iter().filter(|p| of.contains(&p.1)).collect();
                *parts[self.rng.below(parts.len())]
            }
        };
        let arms = choices.into_iter().map(|c| {
            let index = None;
            let one = match self.rng.below(5) {
                0 if !to_variable => vec![],
                1 if !to_variable => {
                    let value = Ex::new(name, at.iter().map(|i| (o, *i)).collect(), move |n| {
                        at.iter().map(|i| n.values[o][*i]).collect()
                    });
                    vec![St::Assign { of: o, at: at.to_vec(), index, values: vec![(value, None)] }]
                }
                _ => {
                    let value = self.value(at.len());
                    vec![match to_variable {
                        true => St::Variable { name, of: o, at: at.to_vec(), index, value },
                        false => St::Assign { of: o, at: at.to_vec(), index, values: vec![(value, None)] },
                    }]
                }
            };
            (c, one)
        });
        let arms = arms.collect();
        let word = if to_variable { ":=" } else { "<=" };
        St::Case { matching, select: Some(format!("{name} {word}")), selector, arms }
    }

    /// A loop around the statements that `f` makes.
    pub fn around(&mut self, f: impl FnOnce(&mut Self) -> Vec<St>) -> St {
        let depth = self.loops;
        let k = 1 + self.rng.below(4) as i64;
        let a_range = |text: &str, f: fn(i64) -> Vec<i64>, of: Option<usize>| Pace::For {
            text: text.to_owned(),
            values: Rc::new(move |n| f(of.map_or(0, |k| n.loops[k]))),
            reads: Vec::new(),
        };
        let outer = depth.checked_sub(1).filter(|k| !self.counts[*k]);
        let pace = match (self.rng.below(16), outer) {
            (0..=3, _) => a_range("0 to 3", |_| vec![0, 1, 2, 3], None),
            (4, _) => a_range("3 downto 0", |_| vec![3, 2, 1, 0], None),
            (5, _) => a_range("d'range", |_| vec![3, 2, 1, 0], None),
            (6, _) => a_range("y1'reverse_range", |_| vec![3, 2, 1, 0], None),
            (7, _) => a_range("1 to 2", |_| vec![1, 2], None),
            (8, _) if self.rng.below(4) == 0 => a_range("2 to 1", |_| vec![], None),
            (9, _) if self.rng.below(12) == 0 => {
                let values: Range = Rc::new(|n| (0..=n.values[10][0]).collect());
                Pace::For { text: "0 to i".into(), values, reads: all(10) }
            }
            (8..=10, Some(o)) => a_range(&format!("j{o} downto 0"), |j| (0..=j).rev().collect(), Some(o)),
            (11 | 12, Some(o)) => a_range(&format!("j{o} + 1 to 3"), |j| (j + 1..4).collect(), Some(o)),
            (13, _) => {
                let more = (self.rng.below(20) == 0).then(|| self.level());
                Pace::While(k, more)
            }
            (14, _) => Pace::Bare(k),
            _ => a_range("2 downto 0", |_| vec![2, 1, 0], None),
        };
        self.counts[depth] = !matches!(pace, Pace::For { .. });
        let label = self.label;
        self.label += 1;
        self.loops += 1;
        self.labels.push(label);
        let body = f(self);
        self.labels.pop();
        self.loops -= 1;
        St::Loop { depth, label, pace, body }
    }

    /// A statement of this module.
    pub fn flow(&mut self, depth: usize, of: &[usize]) -> St {
        let inner = depth.saturating_sub(1);
        match self.rng.below(7) {
            0 | 1 => {
                let (matching, selector, choices) = self.cases();
                let arms = choices.into_iter().map(|c| (c, if self.rng.below(5) == 0 { vec![St::Null] } else { self.body(inner, of) }));
                let arms = arms.collect();
                St::Case { matching, select: None, selector, arms }
            }
            2..=4 if self.loops > 0 => {
                let to = match self.rng.below(4) {
                    0 => self.rng.below(self.loops),
                    _ => self.loops - 1,
                };
                let is_named = to + 1 != self.loops || self.rng.below(3) == 0;
                let label = is_named.then(|| self.labels[to]);
                let is_next = self.rng.below(2) == 0;
                if self.rng.below(3) == 0 {
                    // Behind another statement.
                    let mut body = vec![self.assign(of)];
                    body.push(St::Jump { is_next, depth: to, label, condition: None });
                    return St::If(vec![(self.condition(), body)], vec![]);
                }
                let condition = Some(self.condition());
                St::Jump { is_next, depth: to, label, condition }
            }
            _ if self.loops < DEPTH && (self.loops == 0 || depth > 0) => self.around(|m| m.body(inner, of)),
            _ => self.selected(of),
        }
    }

    /// Statements that assign everything, and then a part of it.
    pub fn combinational(&mut self, of: &[usize]) -> Vec<St> {
        let mut list = Vec::new();
        for o in of {
            let at: Vec<usize> = (0..all(*o).len()).collect();
            let values = vec![(self.value(at.len()), None)];
            list.push(St::Assign { of: *o, at, index: None, values });
        }
        for _ in 0..1 + self.rng.below(2) {
            list.push(match self.rng.below(3) {
                0 => self.flow(2, of),
                _ => self.around(|m| m.body(2, of)),
            });
        }
        list
    }
}

/// The loop `s` with the text of its body.
pub fn show_loop(s: &St, body: &str, out: &mut String) {
    let St::Loop { depth, label, pace, .. } = s else {
        unreachable!("it is a loop");
    };
            let (head, start) = match pace {
                Pace::For { text, .. } => (format!("l{label} : for j{depth} in {text} loop\n"), String::new()),
                Pace::While(k, more) => {
                    let more = more.as_ref().map_or(String::new(), |c| format!(" and {}", c.text));
                    let head = format!("w{depth} := 0;\nl{label} : while w{depth} < {k}{more} loop\n");
                    (head, format!("w{depth} := w{depth} + 1;\n"))
                }
                Pace::Bare(k) => (
                    format!("w{depth} := 0;\nl{label} : loop\n"),
                    format!("exit when w{depth} = {k};\nw{depth} := w{depth} + 1;\n"),
                ),
            };
            out.push_str(&head);
            out.push_str(&start);
            out.push_str(body);
            let _ = writeln!(out, "end loop l{label};");
}

pub fn show(s: &St, out: &mut String) {
    match s {
        St::Loop { body, .. } => {
            let mut text = String::new();
            super::show(body, &mut text);
            show_loop(s, &text, out);
        }
        St::Jump { is_next, label, condition, .. } => {
            out.push_str(if *is_next { "next" } else { "exit" });
            if let Some(label) = label {
                let _ = write!(out, " l{label}");
            }
            if let Some(c) = condition {
                let _ = write!(out, " when {}", c.text);
            }
            out.push_str(";\n");
        }
        St::Case { matching, select, selector, arms } => {
            let mark = if *matching { "?" } else { "" };
            if let Some(target) = select {
                let _ = write!(out, "with {} select{mark} {target}", selector.text);
                for (k, (c, body)) in arms.iter().enumerate() {
                    let value = match body.as_slice() {
                        [St::Assign { values, .. }] => &values[0].0.text,
                        [St::Variable { value, .. }] => &value.text,
                        _ => "unaffected",
                    };
                    let _ = write!(out, "{} {value} when {}", if k > 0 { "," } else { "" }, c.text);
                }
                out.push_str(";\n");
                return;
            }
            let _ = writeln!(out, "case{mark} {} is", selector.text);
            for (c, body) in arms {
                let _ = writeln!(out, "when {} =>", c.text);
                super::show(body, out);
            }
            let _ = writeln!(out, "end case{mark};");
        }
        _ => unreachable!("a statement of the other module"),
    }
}

pub fn run(s: &St, now: &mut Now, drives: &mut [Vec<i64>]) -> Flow {
    match s {
        St::Loop { depth, pace, body, .. } => {
            let d = *depth;
            let values = match pace {
                Pace::For { values, .. } => values(now),
                Pace::While(k, _) | Pace::Bare(k) => (1..=*k).collect(),
            };
            let place = if let Pace::For { .. } = pace { d } else { DEPTH + d };
            if place != d {
                now.loops[place] = 0;
            }
            for v in values {
                if let Pace::While(_, Some(c)) = pace
                    && !c.holds(now)
                {
                    break;
                }
                now.loops[place] = v;
                match super::run(body, now, drives) {
                    Flow::Falls => {}
                    Flow::Next(k) if k == d => {}
                    Flow::Exit(k) if k == d => break,
                    to => return to,
                }
            }
            Flow::Falls
        }
        St::Jump { is_next, depth, condition, .. } => {
            match (condition.as_ref().is_none_or(|c| c.holds(now)), is_next) {
                (false, _) => Flow::Falls,
                (_, true) => Flow::Next(*depth),
                (_, false) => Flow::Exit(*depth),
            }
        }
        St::Case { matching, selector, arms, .. } => {
            let v = (selector.value)(now);
            if *matching && v.contains(&8) {
                return Flow::Error;
            }
            let arm = arms.iter().find(|a| (a.0.is)(&v)).expect("one alternative is chosen");
            super::run(&arm.1, now, drives)
        }
        _ => unreachable!("a statement of the other module"),
    }
}

/// The variables that say whether a jump of the statements was taken.
fn flags(body: &[St], out: &mut Vec<String>) {
    for s in body {
        match s {
            St::Jump { is_next, depth, .. } => {
                let flag = format!("f_{}{depth}", if *is_next { "next" } else { "exit" });
                if !out.contains(&flag) {
                    out.push(flag);
                }
            }
            St::If(arms, otherwise) => {
                arms.iter().for_each(|a| flags(&a.1, out));
                flags(otherwise, out);
            }
            St::Case { arms, .. } => arms.iter().for_each(|a| flags(&a.1, out)),
            St::Loop { depth, body, .. } => {
                let mut own = Vec::new();
                flags(body, &mut own);
                own.retain(|f| !f.ends_with(&depth.to_string()) && !out.contains(f));
                out.extend(own);
            }
            _ => {}
        }
    }
}

/// The same statements without a loop, written out by hand; false where the
/// iterations are not known.
pub fn unrolled(body: &[St], now: &mut Now, out: &mut String) -> bool {
    let fix = |text: &str, now: &Now| {
        (0..DEPTH).fold(text.to_owned(), |t, k| t.replace(&format!("j{k}"), &now.loops[k].to_string()))
    };
    let Some((s, rest)) = body.split_first() else { return true };
    let is_done = match s {
        St::If(arms, otherwise) => {
            for (k, (c, body)) in arms.iter().enumerate() {
                let _ = writeln!(out, "{} {} then", ["if", "elsif"][k.min(1)], fix(&c.text, now));
                if !unrolled(body, now, out) {
                    return false;
                }
            }
            out.push_str("else\nnull;\n");
            let is_done = unrolled(otherwise, now, out);
            out.push_str("end if;\n");
            is_done
        }
        St::Case { matching, select: None, selector, arms } => {
            let mark = if *matching { "?" } else { "" };
            let _ = writeln!(out, "case{mark} {} is", fix(&selector.text, now));
            for (c, body) in arms {
                let _ = writeln!(out, "when {} => null;", c.text);
                if !unrolled(body, now, out) {
                    return false;
                }
            }
            let _ = writeln!(out, "end case{mark};");
            true
        }
        St::Jump { is_next, depth, condition, .. } => {
            let c = condition.as_ref().map_or("true".to_owned(), |c| fix(&c.text, now));
            let word = if *is_next { "next" } else { "exit" };
            let _ = writeln!(out, "f_{word}{depth} := {c};");
            true
        }
        St::Loop { depth, pace: Pace::For { values, reads, .. }, body, .. } if reads.is_empty() => {
            let mut own = Vec::new();
            flags(body, &mut own);
            let next = format!("f_next{depth}");
            let _ = writeln!(out, "f_exit{depth} := false;");
            own.retain(|f| *f != next);
            for v in values(now) {
                now.loops[*depth] = v;
                let _ = writeln!(out, "{next} := false;");
                if !own.is_empty() {
                    let _ = writeln!(out, "if not ({}) then", own.join(" or "));
                }
                if !unrolled(body, now, out) {
                    return false;
                }
                if !own.is_empty() {
                    out.push_str("end if;\n");
                }
            }
            true
        }
        St::Loop { .. } => false,
        s => {
            let mut text = String::new();
            super::show(std::slice::from_ref(s), &mut text);
            out.push_str(&fix(&text, now));
            true
        }
    };
    let mut jumps = Vec::new();
    flags(std::slice::from_ref(s), &mut jumps);
    if !is_done || rest.is_empty() || jumps.is_empty() {
        return is_done && unrolled(rest, now, out);
    }
    let _ = writeln!(out, "if not ({}) then", jumps.join(" or "));
    let is_done = unrolled(rest, now, out);
    out.push_str("end if;\n");
    is_done
}

/// The items of a process with loops, case statements and selected
/// assignments drive in every cycle what the process does, and so do those of
/// the same process with its loops unrolled by hand (WS-2, WS-9). `WORD_SEED`,
/// `WORD_LOOPS` and `WORD_CYCLES` run others.
#[test]
fn loops_and_cases_change_what_their_source_does() {
    let count = number("WORD_LOOPS", if cfg!(debug_assertions) { 150 } else { 1500 });
    let (forms, latches, stores, edges) = compare(count, Kind::Flow);
    let items: usize = forms.values().map(|f| f.0).sum();
    assert!(forms.values().all(|f| f.0 > 0), "{forms:?}");
    assert!(latches as u64 * 20 > count && stores as u64 * 50 > count);
    assert!(items as u64 * 4 > count && edges > items, "{items} of {count} have items");
}
