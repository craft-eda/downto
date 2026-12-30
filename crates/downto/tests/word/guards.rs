//! Generated blocks with guards, guarded signals and assignments of `null`,
//! and a model of their simulation (WS-5, WS-7, WS-8, WS-10).
//!
//! The model knows nothing of the stage. A driver has a value or is off, the
//! signal of several drivers is resolved from those that are on (LRM 14.7.3.2),
//! and GUARD has the value of its condition in every cycle (LRM 14.7.4). After
//! each cycle, delta cycles included, an item has to drive what its process
//! does. Where it keeps a value in place of a driver that is off, the signal has
//! to have that value. Some signals are forced and released, their driving or
//! their effective value (LRM 14.7.3.2, 14.7.3.3).
use super::common::{mutate::Rng, pool};
use super::{AND, Eval, LOGIC, NOT, Reused, V, X01, check_report, logic, number, table};
use downto::api::{ElabRequest, Severity, WordLimits};
use downto::design::{self, ExprId, ObjectId};
use downto::dump;
use downto::word::{Driven, ExprKind, Forced, ItemKind, Off, Outcome, Rule, Source, Start};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

/// The inputs, with the index values from the left and how many values an
/// element has. The targets `t0` to `t3` stand behind them.
const INPUTS: [(&str, &[i64], i64); 8] = [
    ("c", &[], 9),
    ("k", &[], 9),
    ("en", &[], 9),
    ("r", &[], 9),
    ("s", &[], 9),
    ("e", &[], 9),
    ("d", &[3, 2, 1, 0], 9),
    ("i", &[], 4),
];
const D: usize = 6;
const I: usize = 7;
const TARGETS: usize = 4;
const BLOCKS: usize = 3;

/// The function `resolved` of two values (LRM 16.7).
pub const RESOLVED: [&str; 9] = [
    "UUUUUUUUU",
    "UXXXXXXXX",
    "UX0X0000X",
    "UXX11111X",
    "UX01ZWLHX",
    "UX01WWWWX",
    "UX01LWLWX",
    "UX01HWWHX",
    "UXXXXXXXX",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Plain,
    Bus,
    Register,
}

struct Target {
    kind: Kind,
    len: usize,
    start: Option<Vec<i64>>,
}

struct Now {
    values: Vec<Vec<i64>>,
    last: Vec<Vec<i64>>,
    events: HashSet<(usize, usize)>,
    guards: [bool; BLOCKS],
    changed: [bool; BLOCKS],
}

fn show(v: &[i64]) -> String {
    let text: String = v.iter().map(|v| LOGIC.as_bytes()[*v as usize] as char).collect();
    if v.len() == 1 { format!("'{text}'") } else { format!("\"{text}\"") }
}

fn name(signal: usize) -> String {
    match INPUTS.get(signal) {
        Some(s) => s.0.to_owned(),
        None => format!("t{}", signal - INPUTS.len()),
    }
}

#[derive(Clone)]
enum E {
    Literal(Vec<i64>),
    Signal(usize),
    /// An element by its place from the left.
    Element(usize, usize),
    Indexed,
    Variable,
    Not(Box<E>),
    And(Box<E>, Box<E>),
}

impl E {
    fn text(&self) -> String {
        match self {
            E::Literal(v) => show(v),
            E::Signal(s) => name(*s),
            E::Element(s, i) => format!("{}({})", name(*s), 3 - i),
            E::Indexed => "d(i)".into(),
            E::Variable => "x".into(),
            E::Not(a) => format!("(not {})", a.text()),
            E::And(a, b) => format!("({} and {})", a.text(), b.text()),
        }
    }

    fn value(&self, n: &Now, x: i64) -> Vec<i64> {
        match self {
            E::Literal(v) => v.clone(),
            E::Signal(s) => n.values[*s].clone(),
            E::Element(s, i) => vec![n.values[*s][*i]],
            E::Indexed => vec![n.values[D][3 - n.values[I][0] as usize]],
            E::Variable => vec![x],
            E::Not(a) => {
                let v = a.value(n, x).into_iter();
                v.map(|v| logic(NOT.as_bytes()[v as usize])).collect()
            }
            E::And(a, b) => {
                let (a, b) = (a.value(n, x), b.value(n, x));
                a.into_iter().zip(b).map(|(a, b)| table(&AND, a, b)).collect()
            }
        }
    }

    fn reads(&self, out: &mut HashSet<usize>) {
        match self {
            E::Literal(_) | E::Variable => {}
            E::Signal(s) | E::Element(s, _) => out.extend([*s]),
            E::Indexed => out.extend([D, I]),
            E::Not(a) => a.reads(out),
            E::And(a, b) => {
                a.reads(out);
                b.reads(out);
            }
        }
    }
}

#[derive(Clone)]
enum C {
    Is(usize, i64),
    /// An edge of a clock, by `stable`, `event` or a function.
    Edge(usize, bool, usize),
    Guard(usize),
    And(Box<C>, Box<C>),
    Or(Box<C>, Box<C>),
    Not(Box<C>),
}

impl C {
    fn text(&self) -> String {
        match self {
            C::Is(I, v) => format!("i = {v}"),
            C::Is(s, v) => format!("{} = {}", name(*s), show(&[*v])),
            C::Edge(s, rises, form) => {
                let (s, level) = (name(*s), if *rises { 1 } else { 0 });
                match form {
                    0 => format!("not {s}'stable and {s} = '{level}'"),
                    1 => format!("{s}'event and {s} = '{level}'"),
                    _ => format!("{}_edge({s})", if *rises { "rising" } else { "falling" }),
                }
            }
            C::Guard(_) => "guard".into(),
            C::And(a, b) => format!("({}) and ({})", a.text(), b.text()),
            C::Or(a, b) => format!("({}) or ({})", a.text(), b.text()),
            C::Not(a) => format!("not ({})", a.text()),
        }
    }

    fn holds(&self, n: &Now) -> bool {
        match self {
            C::Is(s, v) => n.values[*s][0] == *v,
            C::Edge(s, rises, form) => {
                let to = 2 + i64::from(*rises);
                let x01 = |v: i64| logic(X01.as_bytes()[v as usize]);
                let (new, old) = (n.values[*s][0], n.last[*s][0]);
                n.events.contains(&(*s, 0))
                    && match form {
                        2 => x01(new) == to && x01(old) == 5 - to,
                        _ => new == to,
                    }
            }
            C::Guard(b) => n.guards[*b],
            C::And(a, b) => a.holds(n) && b.holds(n),
            C::Or(a, b) => a.holds(n) || b.holds(n),
            C::Not(a) => !a.holds(n),
        }
    }

    fn reads(&self, out: &mut HashSet<usize>, guard: &mut bool) {
        match self {
            C::Is(s, _) | C::Edge(s, ..) => out.extend([*s]),
            C::Guard(_) => *guard = true,
            C::And(a, b) | C::Or(a, b) => {
                a.reads(out, guard);
                b.reads(out, guard);
            }
            C::Not(a) => a.reads(out, guard),
        }
    }
}

enum S {
    /// The target, the places in it, whether the index `i` chooses one of
    /// these, and the value, none for `null`.
    Signal(usize, Vec<usize>, bool, Option<E>),
    Variable(E),
    If(Vec<(C, Vec<S>)>, Vec<S>),
}

fn target(t: usize, at: &[usize], indexed: bool, len: usize) -> String {
    match at {
        _ if indexed => format!("t{t}(i)"),
        _ if at.len() == len => format!("t{t}"),
        [i] => format!("t{t}({})", 3 - i),
        _ => format!("t{t}({} downto {})", 3 - at[0], 3 - at[at.len() - 1]),
    }
}

/// A driver: none for each element that is off.
type Drivers = BTreeMap<(usize, usize), Option<i64>>;

fn run(body: &[S], n: &Now, x: &mut i64, out: &mut Drivers) {
    for s in body {
        match s {
            S::Variable(v) => *x = v.value(n, *x)[0],
            S::If(arms, otherwise) => {
                let arm = arms.iter().find(|a| a.0.holds(n));
                run(arm.map_or(otherwise, |a| &a.1), n, x, out);
            }
            S::Signal(t, at, indexed, v) => {
                let v = v.as_ref().map(|v| v.value(n, *x));
                let chosen = [3 - n.values[I][0] as usize];
                let at = if *indexed { &chosen[..] } else { at };
                for (k, i) in at.iter().enumerate() {
                    out.insert((*t, *i), v.as_ref().map(|v| v[k]));
                }
            }
        }
    }
}

fn reads(body: &[S], out: &mut HashSet<usize>, guard: &mut bool) {
    for s in body {
        match s {
            S::Variable(v) => v.reads(out),
            S::Signal(_, _, indexed, v) => {
                out.extend(indexed.then_some(I));
                v.iter().for_each(|v| v.reads(out));
            }
            S::If(arms, otherwise) => {
                for (c, body) in arms {
                    c.reads(out, guard);
                    reads(body, out, guard);
                }
                reads(otherwise, out, guard);
            }
        }
    }
}

/// The elements that the statements drive (LRM 14.7.2).
fn drives(body: &[S], out: &mut HashSet<(usize, usize)>) {
    for s in body {
        match s {
            S::Variable(_) => {}
            S::Signal(t, at, ..) => out.extend(at.iter().map(|i| (*t, *i))),
            S::If(arms, otherwise) => {
                arms.iter().for_each(|a| drives(&a.1, out));
                drives(otherwise, out);
            }
        }
    }
}

fn write(body: &[S], targets: &[Target], out: &mut String) {
    for s in body {
        let _ = match s {
            S::Variable(v) => writeln!(out, "x := {};", v.text()),
            S::Signal(t, at, indexed, v) => {
                let v = v.as_ref().map_or("null".into(), E::text);
                writeln!(out, "{} <= {v};", target(*t, at, *indexed, targets[*t].len))
            }
            S::If(arms, otherwise) => {
                for (k, (c, body)) in arms.iter().enumerate() {
                    let _ = writeln!(out, "{} {} then", ["if", "elsif"][k.min(1)], c.text());
                    write(body, targets, out);
                }
                if !otherwise.is_empty() {
                    out.push_str("else\n");
                    write(otherwise, targets, out);
                }
                writeln!(out, "end if;")
            }
        };
    }
}

struct Process {
    block: usize,
    body: Vec<S>,
    text: String,
    on: HashSet<usize>,
    /// Whether it waits for GUARD.
    guard: bool,
    /// Whether it waits before its first run.
    is_late: bool,
    x: i64,
    drivers: Drivers,
}

/// A process that forces and releases a signal, and has no items.
struct Forcer {
    target: usize,
    /// Whether the driving value, not the effective one.
    is_out: bool,
    /// The value, none for a release.
    arms: Vec<(C, Option<E>)>,
    on: HashSet<usize>,
    /// What the declarative part of the architecture has for it.
    declared: String,
    text: String,
    /// Whether the process has a driver, by a parameter of mode `inout`.
    drives: bool,
    /// Whether the table lists the process for the signal, which it does for a
    /// force in the process itself too.
    is_listed: bool,
}

struct Maker<'a> {
    rng: &'a mut Rng,
    targets: Vec<Target>,
    has_variable: bool,
}

impl Maker<'_> {
    fn literal(&mut self) -> i64 {
        // `'Z'` is rare, as it is refused where it is stored.
        match self.rng.below(40) {
            0 => 4,
            n if n < 30 => 2 + (n as i64 & 1),
            _ => [0, 1, 5, 6, 7, 8][self.rng.below(6)],
        }
    }

    fn value(&mut self, len: usize) -> E {
        match (self.rng.below(8), len) {
            (0, _) => E::Literal((0..len).map(|_| self.literal()).collect()),
            (1, _) => E::Not(Box::new(self.value(len))),
            (2, _) => E::And(Box::new(self.value(len)), Box::new(self.value(len))),
            (3, _) => {
                let t = self.rng.below(TARGETS);
                match (self.targets[t].len, len) {
                    (a, b) if a == b => E::Signal(INPUTS.len() + t),
                    (_, 1) => E::Element(INPUTS.len() + t, self.rng.below(4)),
                    _ => E::Signal(D),
                }
            }
            (_, 4) => E::Signal(D),
            (4, _) if self.has_variable => E::Variable,
            (5, _) => E::Indexed,
            (6, _) => E::Element(D, self.rng.below(4)),
            _ => E::Signal(5),
        }
    }

    fn level(&mut self) -> C {
        match self.rng.below(8) {
            0 => C::Is(I, self.rng.below(4) as i64),
            1 => C::And(Box::new(self.level()), Box::new(self.level())),
            2 => C::Or(Box::new(self.level()), Box::new(self.level())),
            3 => C::Not(Box::new(self.level())),
            _ => C::Is([2, 2, 3, 4, 0][self.rng.below(5)], 2 + self.rng.below(2) as i64),
        }
    }

    fn edge(&mut self, is_guard: bool) -> C {
        let form = match self.rng.below(if is_guard { 12 } else { 3 }) {
            n @ 0..=2 => n,
            _ => 0,
        };
        let edge = C::Edge(self.rng.below(2), self.rng.below(3) > 0, form);
        match self.rng.below(4) {
            0 => C::And(Box::new(edge), Box::new(self.level())),
            _ => edge,
        }
    }

    /// The condition of the guard of the block `b`, in the one before it.
    fn guard(&mut self, b: usize) -> C {
        let own = match self.rng.below(7) {
            0..=3 => self.level(),
            4 | 5 => self.edge(true),
            _ => C::Or(Box::new(self.level()), Box::new(self.edge(true))),
        };
        match self.rng.below(3) {
            0 if b > 0 => {
                let outer = Box::new(C::Guard(b - 1));
                match self.rng.below(2) {
                    0 => C::And(outer, Box::new(own)),
                    _ => C::Or(outer, Box::new(own)),
                }
            }
            _ => own,
        }
    }

    /// The places of a target, and whether an index chooses one of them.
    fn part(&mut self, t: usize) -> (Vec<usize>, bool) {
        match (self.targets[t].len, self.rng.below(8)) {
            (1, _) => (vec![0], false),
            (_, 0) => (vec![self.rng.below(4)], false),
            (_, 1) => (vec![1, 2], false),
            (_, 2) => (vec![0, 1, 2, 3], true),
            _ => (vec![0, 1, 2, 3], false),
        }
    }

    /// A process that forces the signal: in a statement of its own or in a
    /// procedure outside of it, by the name or by a parameter.
    fn forcer(&mut self, t: usize, k: usize) -> Forcer {
        self.has_variable = false;
        let len = self.targets[t].len;
        let ty = if len == 1 { "std_logic" } else { "std_logic_vector(3 downto 0)" };
        let form = self.rng.below(5);
        // A parameter of mode `in` has no driving value to force.
        let is_out = form != 3 && self.rng.below(3) > 0;
        let arms: Vec<(C, Option<E>)> = (0..2 + self.rng.below(2))
            .map(|i| {
                let value = (i != 1).then(|| E::Literal((0..len).map(|_| self.literal()).collect()));
                (self.level(), value)
            })
            .collect();
        let mode = if is_out { "out" } else { "in" };
        let (mut declared, mut text, mut on) = (String::new(), String::new(), HashSet::new());
        for (i, (c, v)) in arms.iter().enumerate() {
            c.reads(&mut on, &mut false);
            let set = |name: &str| match v {
                Some(v) => format!("{name} <= force {mode} {};", v.text()),
                None => format!("{name} <= release {mode};"),
            };
            let (own, f) = (set(&format!("t{t}")), format!("f{k}_{i}"));
            let call = match form {
                0 => own,
                1 => {
                    let _ = writeln!(declared, "procedure {f} is begin {own} end procedure;");
                    format!("{f};")
                }
                2 => {
                    let _ = writeln!(
                        declared,
                        "procedure {f} is\nprocedure g is begin {own} end procedure;\nbegin g; end procedure;"
                    );
                    format!("{f};")
                }
                _ => {
                    let way = if form == 3 { "in" } else { "inout" };
                    let _ = writeln!(
                        declared,
                        "procedure {f}(signal z : {way} {ty}) is begin {} end procedure;",
                        set("z")
                    );
                    format!("{f}(t{t});")
                }
            };
            let _ = writeln!(text, "{} {} then {call}", ["if", "elsif"][i.min(1)], c.text());
        }
        let mut names: Vec<usize> = on.iter().copied().collect();
        names.sort_unstable();
        let list: Vec<String> = names.into_iter().map(name).collect();
        let text = format!("f{k} : process ({}) begin\n{text}end if;\nend process;\n", list.join(", "));
        Forcer { target: t, is_out, arms, on, declared, text, drives: form == 4, is_listed: form == 0 || form == 4 }
    }

    fn value_of(&mut self, at: &[usize], indexed: bool) -> E {
        let len = if indexed { 1 } else { at.len() };
        if len == 2 {
            return E::Literal(vec![self.literal(), self.literal()]);
        }
        self.value(len)
    }

    /// A concurrent assignment to a signal, guarded if that is.
    fn assignment(&mut self, t: usize, block: usize) -> Process {
        self.has_variable = false;
        let kind = self.targets[t].kind;
        let guarded = kind != Kind::Plain || self.rng.below(3) > 0;
        let (at, indexed) = self.part(t);
        let mut arms = Vec::new();
        let mut rest = Vec::new();
        for _ in 0..self.rng.below(3) {
            let c = match self.rng.below(8) {
                0 => C::Guard(block),
                1 => self.edge(false),
                _ => self.level(),
            };
            arms.push((c, vec![S::Signal(t, at.clone(), indexed, Some(self.value_of(&at, indexed)))]));
        }
        if arms.is_empty() || self.rng.below(4) > 0 {
            rest.push(S::Signal(t, at.clone(), indexed, Some(self.value_of(&at, indexed))));
        }
        let of = |s: &[S]| match &s[0] {
            S::Signal(.., Some(v)) => v.text(),
            _ => unreachable!(),
        };
        let mut list: Vec<String> =
            arms.iter().map(|(c, s)| format!("{} when {}", of(s), c.text())).collect();
        list.extend((!rest.is_empty()).then(|| of(&rest)));
        let text = format!(
            "{} <= {}{};\n",
            target(t, &at, indexed, self.targets[t].len),
            if guarded { "guarded " } else { "" },
            list.join(" else ")
        );
        let mut body = if arms.is_empty() { rest } else { vec![S::If(arms, rest)] };
        if guarded {
            let off = (kind != Kind::Plain).then_some(S::Signal(t, at, indexed, None));
            body = vec![S::If(vec![(C::Guard(block), body)], off.into_iter().collect())];
        }
        self.finish(block, body, text)
    }

    fn finish(&mut self, block: usize, body: Vec<S>, text: String) -> Process {
        let (mut on, mut guard) = (HashSet::new(), false);
        reads(&body, &mut on, &mut guard);
        let mut all = HashSet::new();
        drives(&body, &mut all);
        let start = |(t, i): (usize, usize)| {
            let start = &self.targets[t].start;
            ((t, i), Some(start.as_ref().map_or(0, |v| v[i])))
        };
        let drivers = all.into_iter().map(start).collect();
        Process { block, body, text, on, guard, is_late: false, x: 0, drivers }
    }

    fn set(&mut self, t: usize) -> S {
        let (at, indexed) = self.part(t);
        let is_off = self.targets[t].kind != Kind::Plain && self.rng.below(5) < 2;
        let is_own = !indexed && at.len() == self.targets[t].len && self.rng.below(6) == 0;
        let value = (!is_off).then(|| match is_own {
            true => E::Signal(INPUTS.len() + t),
            false => self.value_of(&at, indexed),
        });
        S::Signal(t, at, indexed, value)
    }

    fn sets(&mut self, t: usize, block: usize, depth: usize) -> Vec<S> {
        let mut list = Vec::new();
        for _ in 0..1 + self.rng.below(2) {
            list.push(match self.rng.below(4) {
                0 if depth > 0 => {
                    let c = if self.rng.below(5) == 0 { C::Guard(block) } else { self.level() };
                    let otherwise = match self.rng.below(2) {
                        0 => vec![],
                        _ => self.sets(t, block, depth - 1),
                    };
                    S::If(vec![(c, self.sets(t, block, depth - 1))], otherwise)
                }
                _ => self.set(t),
            });
        }
        list
    }

    /// A process that drives the signal.
    fn process(&mut self, t: usize, block: usize) -> Process {
        self.has_variable = self.rng.below(4) == 0;
        let mut body = Vec::new();
        if self.has_variable {
            self.has_variable = false;
            let store = S::Variable(self.value(1));
            body.push(match self.rng.below(3) {
                0 => store,
                _ => S::If(vec![(self.level(), vec![store])], vec![]),
            });
            self.has_variable = true;
        }
        let len = self.targets[t].len;
        let whole = |v| S::Signal(t, (0..len).collect(), false, v);
        let is_guarded = self.targets[t].kind != Kind::Plain;
        body.extend(match self.rng.below(5) {
            0 => {
                let first = match is_guarded {
                    true => None,
                    false => Some(self.value(len)),
                };
                let c = self.level();
                vec![whole(first), S::If(vec![(c, self.sets(t, block, 0))], vec![])]
            }
            1 => {
                let (r, e) = (C::Is(3, 3), self.edge(false));
                let first = (!is_guarded || self.rng.below(2) == 0).then(|| self.value(len));
                vec![S::If(vec![(r, vec![whole(first)]), (e, self.sets(t, block, 1))], vec![])]
            }
            2 => vec![S::If(vec![(self.edge(false), self.sets(t, block, 1))], vec![])],
            3 => {
                let (c, a) = (self.level(), self.sets(t, block, 1));
                vec![S::If(vec![(c, a)], self.sets(t, block, 1))]
            }
            _ => self.sets(t, block, 1),
        });
        let mut statements = String::new();
        write(&body, &self.targets, &mut statements);
        let mut out = self.finish(block, body, String::new());
        let mut list: Vec<usize> = out.on.iter().copied().collect();
        list.sort_unstable();
        let is_all = out.on.is_empty() && !out.guard || self.rng.below(2) == 0;
        if !is_all && list.len() > 1 && self.rng.below(8) == 0 {
            // One is missing.
            out.on.remove(&list.remove(self.rng.below(list.len())));
        }
        let mut names: Vec<String> = list.into_iter().map(name).collect();
        names.extend(out.guard.then(|| "guard".into()));
        let list = if is_all { "all".into() } else { names.join(", ") };
        let (head, first, last) = match self.rng.below(6) {
            0 if !is_all => (String::new(), format!("wait on {list};\n"), String::new()),
            1 if !is_all => (String::new(), String::new(), format!("wait on {list};\n")),
            _ => (format!(" ({list})"), String::new(), String::new()),
        };
        out.is_late = !first.is_empty();
        out.text = format!(
            "process{head}\nvariable x : std_logic;\nbegin\n{first}{statements}{last}end process;\n"
        );
        out
    }
}

/// The signals whose names stand in `x`.
fn is_waited(w: &downto::word::WordUnit, x: ExprId, signals: &HashMap<ObjectId, usize>, n: &Now) -> bool {
    let (mut todo, mut seen) = (vec![x], HashSet::new());
    while let Some(x) = todo.pop() {
        if !seen.insert(x) {
            continue;
        }
        match &w.exprs[x.index()].kind {
            ExprKind::State(_) => return true,
            ExprKind::Design(design::ExprKind::Object(o)) => {
                if n.events.iter().any(|e| Some(&e.0) == signals.get(o)) {
                    return true;
                }
            }
            k => k.operands(&mut todo),
        }
    }
    false
}

/// What the items of the blocks drive is what the source does in every cycle.
/// `WORD_SEED`, `WORD_GUARDS` and `WORD_CYCLES` run others.
#[test]
fn guarded_drivers_change_when_their_source_does() {
    let count = number("WORD_GUARDS", if cfg!(debug_assertions) { 150 } else { 1500 });
    let cycles = number("WORD_CYCLES", 60);
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0010);
    let inputs: Vec<u64> = (0..count).collect();
    let results = pool::map(&inputs, |i| format!("design {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let mut found: BTreeMap<String, usize> = BTreeMap::new();
        let mut targets = Vec::new();
        for _ in 0..TARGETS {
            let kind = [Kind::Plain, Kind::Bus, Kind::Register, Kind::Register][rng.below(4)];
            let len = [1, 4][rng.below(2)];
            let start = (rng.below(2) == 0).then(|| (0..len).map(|_| rng.below(9) as i64).collect());
            targets.push(Target { kind, len, start });
        }
        let mut m = Maker { rng: &mut rng, targets, has_variable: false };
        let guards: Vec<C> = (0..BLOCKS).map(|b| m.guard(b)).collect();
        let mut list = Vec::new();
        for t in 0..TARGETS {
            for _ in 0..1 + m.rng.below(3) / 2 {
                let block = m.rng.below(BLOCKS);
                list.push(match m.rng.below(5) {
                    0 | 1 => m.process(t, block),
                    _ => m.assignment(t, block),
                });
            }
        }
        let mut forcers = Vec::new();
        for t in 0..TARGETS {
            if m.rng.below(5) == 0 {
                forcers.push(m.forcer(t, forcers.len()));
            }
        }
        let targets = m.targets;

        let mut text = String::from(
            "library ieee; use ieee.std_logic_1164.all;\nentity top is end entity;\n\
             architecture rtl of top is\nsignal c, k, en, r, s, e : std_logic;\n\
             signal d : std_logic_vector(3 downto 0);\nsignal i : integer range 0 to 3;\n",
        );
        for (k, t) in targets.iter().enumerate() {
            let ty = if t.len == 1 { "std_logic" } else { "std_logic_vector(3 downto 0)" };
            let kind = ["", " bus", " register"][t.kind as usize];
            let start = t.start.as_ref().map_or(String::new(), |v| format!(" := {}", show(v)));
            let _ = writeln!(text, "signal t{k} : {ty}{kind}{start};");
        }
        forcers.iter().for_each(|f| text.push_str(&f.declared));
        text.push_str("begin\n");
        forcers.iter().for_each(|f| text.push_str(&f.text));
        for (b, g) in guards.iter().enumerate() {
            let _ = writeln!(text, "b{b} : block ({}) is\nbegin", g.text());
            for (k, p) in list.iter().enumerate().filter(|p| p.1.block == b) {
                let _ = write!(text, "p{k} : {}", p.text);
            }
        }
        text.push_str(&"end block;\n".repeat(BLOCKS));
        text.push_str("end architecture;\n");

        let s = r.load(&[("t.vhd", "work", &text)]);
        let report = s.word(&ElabRequest::new("work", "top"), WordLimits::default()).unwrap();
        for (_, d) in &report.diagnostics {
            assert!(d.severity != Severity::Error, "{}\n{text}", d.message);
        }
        check_report(&report);
        let shown = || format!("{text}\n{}", dump::word(&report));
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let count = INPUTS.len() + TARGETS;
        let objects = (0..).map(ObjectId).zip(&d.unit.objects);
        let signals: HashMap<ObjectId, usize> = objects
            .filter_map(|(i, o)| Some((i, (0..count).find(|s| name(*s) == o.name.as_str())?)))
            .collect();
        // The items by the number of their process.
        let mut items: Vec<(usize, &downto::word::Item)> = Vec::new();
        for (p, q) in d.unit.processes.iter().zip(&w.processes) {
            let label = p.label.as_ref().unwrap().as_str();
            if label.starts_with('f') {
                let Outcome::Refused(r) = &q.outcome else { panic!("{}", shown()) };
                assert_eq!(w.refusals[r.index()].reason.word(), "force", "{}", shown());
                continue;
            }
            let k: usize = label[1..].parse().unwrap();
            match &q.outcome {
                Outcome::Items(of) => items.extend(of.iter().map(|i| (k, &w.items[i.index()]))),
                Outcome::Refused(r) => {
                    let reason = w.refusals[r.index()].reason.word();
                    *found.entry(format!("refused {reason}")).or_default() += 1;
                }
            }
        }
        for (_, i) in &items {
            let kind = match &i.kind {
                ItemKind::Assign { .. } => "assign",
                ItemKind::Register { .. } => "register",
                ItemKind::Latch { .. } => "latch",
                ItemKind::Tristate { off: Off::Null, .. } => "null",
                ItemKind::Tristate { .. } => "Z",
            };
            *found.entry(kind.into()).or_default() += 1;
        }
        *found.entry("forced".into()).or_default() += forcers.len();
        // The table has each driver once more, and tells what is forced.
        for (t, target) in targets.iter().enumerate() {
            let (object, _) = signals.iter().find(|(_, s)| **s == INPUTS.len() + t).unwrap();
            let entry = w.signals.iter().find(|s| s.signal == Driven::Object(*object));
            let label = |p: design::ProcessId| {
                d.unit.processes[p.index()].label.as_ref().unwrap().as_str().to_string()
            };
            let of = entry.iter().flat_map(|s| &s.sources).map(|x| match x {
                Source::Item(i) => label(w.items[i.index()].process),
                Source::Process(p) => label(*p),
                x => panic!("{x:?}: {}", shown()),
            });
            let of: BTreeSet<String> = of.collect();
            let drivers = list.iter().enumerate();
            let drivers = drivers.filter(|(_, p)| p.drivers.keys().any(|k| k.0 == t));
            let mut expected: BTreeSet<String> = drivers.map(|(k, _)| format!("p{k}")).collect();
            for (k, _) in forcers.iter().enumerate().filter(|(_, f)| f.is_listed && f.target == t) {
                expected.insert(format!("f{k}"));
            }
            assert_eq!(of, expected, "t{t}: {}", shown());
            let is_forced = |is_out| forcers.iter().any(|f| f.target == t && f.is_out == is_out);
            let forced = Forced { driving: is_forced(true), effective: is_forced(false) };
            assert_eq!(entry.map(|s| s.forced).unwrap_or_default(), forced, "t{t}: {}", shown());
            if let Some(s) = entry {
                let is_array = target.len > 1;
                let is_right = match &s.resolution {
                    Rule::Elements(r) => is_array && **r == Rule::Resolved,
                    r => !is_array && *r == Rule::Resolved,
                };
                assert!(is_right, "t{t}: {}", shown());
            }
        }
        let initial = |i: &downto::word::Item| match &i.kind {
            ItemKind::Register { initial, .. } | ItemKind::Latch { initial, .. } => {
                Some(super::from_value(&initial.value))
            }
            _ => None,
        };
        let mut stored: Vec<Option<V>> = items.iter().map(|i| initial(i.1)).collect();
        let mut states: Vec<V> = Vec::new();
        for ((_, i), v) in items.iter().zip(&stored) {
            if let Driven::State(_) = i.target.of {
                states.push(v.clone().unwrap());
            }
        }

        let mut now = Now {
            values: INPUTS.iter().map(|s| vec![0; s.1.len().max(1)]).collect(),
            last: Vec::new(),
            events: HashSet::new(),
            guards: [false; BLOCKS],
            changed: [false; BLOCKS],
        };
        now.values.extend(targets.iter().map(|t| t.start.clone().unwrap_or(vec![0; t.len])));
        now.last.clone_from(&now.values);
        // The driving values, and the elements whose driving and effective
        // value is forced, with the latter.
        let mut driving: Vec<Vec<i64>> = now.values[INPUTS.len()..].to_vec();
        let mut is_driven: Vec<bool> = vec![false; TARGETS];
        let mut effective: Vec<Option<Vec<i64>>> = vec![None; TARGETS];
        for cycle in 0..=cycles {
            for (b, g) in guards.iter().enumerate() {
                let v = g.holds(&now);
                now.changed[b] = v != now.guards[b];
                now.guards[b] = v;
            }
            for p in &mut list {
                let has_event = now.events.iter().any(|e| p.on.contains(&e.0));
                if cycle == 0 && !p.is_late || has_event || p.guard && now.changed[p.block] {
                    run(&p.body, &now, &mut p.x, &mut p.drivers);
                }
            }
            // The values of the next cycle.
            let mut next = now.values.clone();
            let mut set: Vec<Option<Vec<i64>>> = vec![None; TARGETS];
            for f in &forcers {
                if cycle > 0 && !now.events.iter().any(|e| f.on.contains(&e.0)) {
                    continue;
                }
                let Some((_, v)) = f.arms.iter().find(|a| a.0.holds(&now)) else { continue };
                let v = v.as_ref().map(|v| v.value(&now, 0));
                match f.is_out {
                    true => {
                        is_driven[f.target] = v.is_some();
                        set[f.target] = v;
                    }
                    false => effective[f.target] = v,
                }
            }
            for (t, of) in targets.iter().enumerate() {
                for (i, v) in driving[t].iter_mut().enumerate() {
                    if is_driven[t] {
                        *v = set[t].as_ref().map_or(*v, |s| s[i]);
                        continue;
                    }
                    // A driver that no statement assigns to keeps its first value.
                    let start = of.start.as_ref().map_or(0, |v| v[i]);
                    let more = forcers.iter().filter(|f| f.drives && f.target == t).map(|_| start);
                    let on = list.iter().filter_map(|p| p.drivers.get(&(t, i)).copied().flatten());
                    *v = match on.chain(more).reduce(|a, b| table(&RESOLVED, a, b)) {
                        Some(x) => x,
                        None if of.kind == Kind::Register => *v,
                        None => 4,
                    };
                }
                next[INPUTS.len() + t] = effective[t].clone().unwrap_or_else(|| driving[t].clone());
            }
            let seen: HashMap<ObjectId, V> = (signals.iter())
                .map(|(o, s)| {
                    let v = &now.values[*s];
                    (*o, if v.len() == 1 { V::Int(v[0]) } else { super::from_ints(v.iter().copied()) })
                })
                .collect();
            let mut next_states = states.clone();
            for ((k, item), stored) in items.iter().zip(&mut stored) {
                let of = Eval { d, w, signals: &seen, known: RefCell::default(), hold: stored.clone(), states: &states };
                let value = |x: ExprId| of.expr(x).unwrap_or_else(|| panic!("an error: {}", shown()));
                // One that waits first has its first run at an event.
                let runs = match &item.start {
                    Start::Run => true,
                    Start::Wait(on) => cycle > 0 && on.iter().any(|x| is_waited(w, *x, &signals, &now)),
                };
                if !runs {
                    continue;
                }
                let value = match &item.kind {
                    ItemKind::Tristate { enable, data, off: Off::Null } => {
                        (value(*enable).int() == 1).then(|| value(*data))
                    }
                    ItemKind::Assign { .. } | ItemKind::Tristate { .. } => {
                        Some(of.given(item).unwrap_or_else(|| panic!("an error: {}", shown())))
                    }
                    ItemKind::Latch { enable, data, .. } => {
                        if value(*enable).int() == 1 {
                            *stored = Some(value(*data));
                        }
                        stored.clone()
                    }
                    ItemKind::Register { asynchronous, clocks, .. } => {
                        // Its process waits for the clock and what its first
                        // conditions and values read.
                        let mut on = asynchronous.iter().flat_map(|a| [a.condition, a.value]);
                        let has_event = cycle == 0 || on.any(|x| is_waited(w, x, &signals, &now));
                        let arm = asynchronous.iter().find(|a| value(a.condition).int() == 1);
                        let clock = clocks.iter().find(|c| {
                            let ExprKind::Design(design::ExprKind::Object(o)) = &w.exprs[c.edge.clock.index()].kind
                            else {
                                panic!("{}", shown());
                            };
                            let s = signals[o];
                            now.events.contains(&(s, 0))
                                && c.edge.from.contains(&now.last[s][0])
                                && c.edge.to.contains(&now.values[s][0])
                        });
                        match (arm, clock) {
                            (Some(a), c) if has_event || c.is_some() => *stored = Some(value(a.value)),
                            (None, Some(c)) => *stored = Some(value(c.data)),
                            _ => {}
                        }
                        stored.clone()
                    }
                };
                if let Driven::State(s) = item.target.of {
                    next_states[s.index()] = value.unwrap();
                    continue;
                }
                // The names of its elements, also where it is off.
                let any = match &item.kind {
                    ItemKind::Tristate { data, off: Off::Null, .. } => of.expr(*data).unwrap(),
                    _ => value.clone().unwrap(),
                };
                let mut names = HashMap::new();
                of.driven(item, &any, &mut names);
                for (n, v) in names {
                    let (n, i) = match n.split_once('(') {
                        Some((n, l)) => (n, 3 - l.trim_end_matches(')').parse::<usize>().unwrap()),
                        None => (n.as_str(), 0),
                    };
                    let t: usize = n[1..].parse().unwrap();
                    let is_kept = !matches!(item.kind, ItemKind::Tristate { off: Off::Null, .. });
                    let expected = match list[*k].drivers[&(t, i)] {
                        // The signal keeps its value.
                        None if is_kept => {
                            assert_eq!(targets[t].kind, Kind::Register, "{}", shown());
                            Some(driving[t][i])
                        }
                        v => v,
                    };
                    assert!(
                        expected == value.as_ref().map(|_| v),
                        "cycle {cycle}: p{k} drives t{t} from the left {i} with {expected:?} and \
                         the item with {v} if {}, from {:?}, events {:?}\n{}",
                        value.is_some(),
                        now.values,
                        now.events,
                        shown()
                    );
                }
            }
            states = next_states;
            // Changes of the inputs, or a delta cycle.
            for (s, (_, _, count)) in INPUTS.iter().enumerate() {
                for v in &mut next[s] {
                    if rng.below(if s < 2 { 2 } else { 5 }) == 0 {
                        *v = match (rng.below(5), count) {
                            (0, _) | (_, 4) => rng.below(*count as usize) as i64,
                            _ => 2 + rng.below(2) as i64,
                        };
                    }
                }
            }
            now.events.clear();
            for (s, new) in next.into_iter().enumerate() {
                for (i, v) in new.into_iter().enumerate() {
                    if now.values[s][i] != v {
                        now.last[s][i] = now.values[s][i];
                        now.values[s][i] = v;
                        now.events.insert((s, i));
                    }
                }
            }
        }
        found
    });
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for (k, n) in results.into_iter().flatten() {
        *found.entry(k).or_default() += n;
    }
    println!("{found:?}");
    for kind in ["null", "latch", "register", "assign", "forced"] {
        assert!(found.get(kind).is_some_and(|n| *n as u64 * 10 > count), "{kind}: {found:?}");
    }
}
