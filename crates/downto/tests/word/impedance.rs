//! Generated drivers that are `'Z'` on some paths and in some elements, and a
//! model of what they drive (WS-10).
//!
//! The model knows nothing of the stage. It computes what each process gives the
//! elements of its target. The items have to drive the same, each element once.
//! No input is `'Z'` and no operation gives it, so an element that is `'Z'` in
//! one execution and not in another comes from a literal: it has to be that of a
//! three-state driver, which is on when the element is not `'Z'`.
use super::common::{mutate::Rng, pool};
use super::{AND, Eval, LOGIC, NOT, Reused, V, check_report, logic, number, table};
use downto::api::{ElabRequest, Severity, WordLimits};
use downto::design::ObjectId;
use downto::dump;
use downto::word::{ItemKind, Off, Outcome};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

const Z: i64 = 4;
/// The constant of the design, with its index values from 7 down to 0.
const TABLE: &str = "ZZZ01ZZ1";

/// A run of elements: its name after that of the target, and the index values.
type Named = (&'static str, &'static [i64]);

/// The types of the targets: how the elements are named after the target, from
/// the left, and in runs of an array each.
const TYPES: [(&str, &[Named]); 6] = [
    ("std_logic", &[("", &[])]),
    ("std_logic_vector(7 downto 0)", &[("", &[7, 6, 5, 4, 3, 2, 1, 0])]),
    ("std_logic_vector(0 to 3)", &[("", &[0, 1, 2, 3])]),
    ("std_logic_vector(0 downto 0)", &[("", &[0])]),
    ("pair", &[(".x", &[]), (".w", &[3, 2, 1, 0])]),
    ("list", &[("(0)", &[3, 2, 1, 0]), ("(1)", &[3, 2, 1, 0])]),
];

struct Now {
    en: i64,
    oe: i64,
    a: i64,
    /// The elements 7 down to 0.
    d: Vec<i64>,
    i: i64,
}

fn show(v: &[i64]) -> String {
    v.iter().map(|v| LOGIC.as_bytes()[*v as usize] as char).collect()
}

enum C {
    En,
    Oe,
    D(usize),
    I(i64),
    And(Box<C>, Box<C>),
    Not(Box<C>),
}

impl C {
    fn text(&self) -> String {
        match self {
            C::En => "en = '1'".into(),
            C::Oe => "oe = '0'".into(),
            C::D(k) => format!("d({}) = '1'", 7 - k),
            C::I(v) => format!("i = {v}"),
            C::And(a, b) => format!("({}) and ({})", a.text(), b.text()),
            C::Not(a) => format!("not ({})", a.text()),
        }
    }

    fn holds(&self, n: &Now) -> bool {
        match self {
            C::En => n.en == 3,
            C::Oe => n.oe == 2,
            C::D(k) => n.d[*k] == 3,
            C::I(v) => n.i == *v,
            C::And(a, b) => a.holds(n) && b.holds(n),
            C::Not(a) => !a.holds(n),
        }
    }
}

/// A value: an element where `one` is told, or else an array.
enum E {
    Bit(i64),
    Bits(Vec<i64>),
    A,
    /// Elements of `d` or of the constant, by the place of the first and the
    /// number of them; none for one element.
    D(usize, Option<usize>),
    Table(usize, Option<usize>),
    Variable,
    Not(Box<E>),
    And(Box<E>, Box<E>),
    /// The value, or 'Z', by a function.
    Gate(Box<E>, C),
    Join(Vec<E>),
    /// The value of each element, with the text.
    Named(String, Vec<E>, Vec<usize>),
}

impl E {
    fn text(&self) -> String {
        let name = |n: &str, from: usize, count: &Option<usize>| match count {
            None => format!("{n}({})", 7 - from),
            Some(c) => format!("{n}({} downto {})", 7 - from, 8 - from - c),
        };
        match self {
            E::Bit(v) => format!("'{}'", show(&[*v])),
            E::Bits(v) => format!("std_logic_vector'(\"{}\")", show(v)),
            E::A => "a".into(),
            E::D(from, count) => name("d", *from, count),
            E::Table(from, count) => name("table", *from, count),
            E::Variable => "m".into(),
            E::Not(a) => format!("(not {})", a.text()),
            E::And(a, b) => format!("({} and {})", a.text(), b.text()),
            E::Gate(a, c) => format!("gate({}, {})", a.text(), c.text()),
            E::Join(list) => {
                let list: Vec<String> = list.iter().map(E::text).collect();
                format!("std_logic_vector'({})", list.join(" & "))
            }
            E::Named(text, ..) => text.clone(),
        }
    }

    fn value(&self, n: &Now, m: &[i64]) -> Vec<i64> {
        let part = |v: &[i64], from: usize, count: &Option<usize>| v[from..from + count.unwrap_or(1)].to_vec();
        match self {
            E::Bit(v) => vec![*v],
            E::Bits(v) => v.clone(),
            E::A => vec![n.a],
            E::D(from, count) => part(&n.d, *from, count),
            E::Table(from, count) => {
                let of: Vec<i64> = TABLE.bytes().map(logic).collect();
                part(&of, *from, count)
            }
            E::Variable => m.to_vec(),
            E::Not(a) => {
                let v = a.value(n, m).into_iter();
                v.map(|v| logic(NOT.as_bytes()[v as usize])).collect()
            }
            E::And(a, b) => {
                let (a, b) = (a.value(n, m), b.value(n, m));
                a.into_iter().zip(b).map(|(a, b)| table(&AND, a, b)).collect()
            }
            E::Gate(a, c) => {
                let v = a.value(n, m);
                if c.holds(n) { v } else { vec![Z; v.len()] }
            }
            E::Join(list) => list.iter().flat_map(|e| e.value(n, m)).collect(),
            E::Named(_, list, of) => of.iter().flat_map(|k| list[*k].value(n, m)).collect(),
        }
    }
}

enum S {
    /// The place of the first element, the name and the value.
    Signal(usize, String, E),
    Variable(E),
    If(C, Vec<S>, Vec<S>),
    Case(Vec<(i64, Vec<S>)>, Vec<S>),
}

fn write(body: &[S], out: &mut String) {
    for s in body {
        let _ = match s {
            S::Signal(_, name, v) => writeln!(out, "{name} <= {};", v.text()),
            S::Variable(v) => writeln!(out, "m := {};", v.text()),
            S::If(c, yes, no) => {
                let _ = writeln!(out, "if {} then", c.text());
                write(yes, out);
                out.push_str("else\n");
                write(no, out);
                writeln!(out, "end if;")
            }
            S::Case(arms, no) => {
                out.push_str("case i is\n");
                for (v, body) in arms {
                    let _ = writeln!(out, "when {v} =>");
                    write(body, out);
                }
                out.push_str("when others =>\n");
                write(no, out);
                writeln!(out, "end case;")
            }
        };
    }
}

fn run(body: &[S], n: &Now, m: &mut Vec<i64>, out: &mut [i64]) {
    for s in body {
        match s {
            S::Signal(from, _, v) => {
                let v = v.value(n, m);
                out[*from..from + v.len()].copy_from_slice(&v);
            }
            S::Variable(v) => *m = v.value(n, m),
            S::If(c, yes, no) => run(if c.holds(n) { yes } else { no }, n, m, out),
            S::Case(arms, no) => {
                let arm = arms.iter().find(|a| a.0 == n.i);
                run(arm.map_or(no, |a| &a.1), n, m, out);
            }
        }
    }
}

struct Maker<'r> {
    rng: &'r mut Rng,
    /// The number of elements of the variable; none for one element.
    variable: Option<Option<usize>>,
}

impl Maker<'_> {
    fn condition(&mut self, depth: usize) -> C {
        match self.rng.below(if depth < 2 { 9 } else { 6 }) {
            0 | 1 => C::En,
            2 | 3 => C::Oe,
            4 => C::D(self.rng.below(8)),
            5 => C::I(self.rng.below(4) as i64),
            6 | 7 => C::And(self.condition(depth + 1).into(), self.condition(depth + 1).into()),
            _ => C::Not(self.condition(depth + 1).into()),
        }
    }

    fn bit(&mut self, depth: usize) -> E {
        match self.rng.below(if depth < 2 { 12 } else { 8 }) {
            0..=2 => E::Bit(Z),
            3 => E::Bit([0, 1, 2, 3, 5, 6, 7, 8][self.rng.below(8)]),
            4 => E::A,
            5 | 6 if self.variable == Some(None) => E::Variable,
            5 => E::Table(self.rng.below(8), None),
            6 | 7 => E::D(self.rng.below(8), None),
            8 => E::Not(self.bit(depth + 1).into()),
            9 => E::And(self.bit(depth + 1).into(), self.bit(depth + 1).into()),
            _ => {
                let v = self.bit(depth + 1);
                E::Gate(v.into(), self.condition(1))
            }
        }
    }

    /// An array of `w` elements, whose subtype is not known from the context.
    fn array(&mut self, w: usize, depth: usize) -> E {
        let from = self.rng.below(9 - w);
        match self.rng.below(if depth < 3 { 11 } else { 5 }) {
            0 => E::Bits((0..w).map(|_| [Z, Z, 2, 3][self.rng.below(4)]).collect()),
            1 => E::Bits(vec![Z; w]),
            2 if self.variable == Some(Some(w)) => E::Variable,
            2 | 3 => E::Table(from, Some(w)),
            4 => E::D(from, Some(w)),
            5 => E::Not(self.array(w, depth + 1).into()),
            6 => E::And(self.array(w, depth + 1).into(), self.array(w, depth + 1).into()),
            7 => {
                // One whose index range the text tells.
                let v = match self.rng.below(3) {
                    0 => E::Bits((0..w).map(|_| [Z, 2, 3][self.rng.below(3)]).collect()),
                    1 => E::Table(from, Some(w)),
                    _ => E::D(from, Some(w)),
                };
                E::Gate(v.into(), self.condition(1))
            }
            _ if w > 1 => {
                let k = 1 + self.rng.below(w - 1);
                let mut one = |w: usize| match w == 1 && self.rng.below(3) > 0 {
                    true => self.bit(depth + 1),
                    false => self.array(w, depth + 1),
                };
                E::Join(vec![one(k), one(w - k)])
            }
            _ => E::D(from, Some(w)),
        }
    }

    /// An array with these index values.
    fn indexed(&mut self, at: &[i64]) -> E {
        if at.len() < 3 || self.rng.below(3) > 0 {
            return self.array(at.len(), 0);
        }
        let ends = [self.rng.below(at.len()), self.rng.below(at.len())];
        let (first, last) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        let list: Vec<E> = (0..2).map(|_| self.bit(1)).collect();
        let to = if at[0] < at[1] { "to" } else { "downto" };
        let (left, right) = (at[first], at[last]);
        let (some, others) = (list[0].text(), list[1].text());
        let text = format!("({left} {to} {right} => {some}, others => {others})");
        let of = (0..at.len()).map(|k| usize::from(k < first || last < k));
        E::Named(text, list, of.collect())
    }

    fn value(&mut self, ty: usize) -> E {
        let runs = TYPES[ty].1;
        let mut of = |at: &[i64]| if at.is_empty() { self.bit(0) } else { self.indexed(at) };
        if let [one] = runs {
            return of(one.1);
        }
        let list: Vec<E> = runs.iter().map(|r| of(r.1)).collect();
        let text: Vec<String> = list.iter().map(|e| e.text()).collect();
        E::Named(format!("({})", text.join(", ")), list, (0..runs.len()).collect())
    }

    /// An assignment to the target `t` or to a part of it.
    fn assigned(&mut self, t: usize, ty: usize) -> S {
        let runs = TYPES[ty].1;
        let whole = self.rng.below(5) < 2;
        if whole {
            return S::Signal(0, format!("t{t}"), self.value(ty));
        }
        let k = self.rng.below(runs.len());
        let from: usize = runs[..k].iter().map(|r| r.1.len().max(1)).sum();
        let (name, at) = (format!("t{t}{}", runs[k].0), runs[k].1);
        if at.is_empty() {
            return S::Signal(from, name, self.bit(0));
        }
        let first = self.rng.below(at.len());
        if self.rng.below(2) == 0 {
            return S::Signal(from + first, format!("{name}({})", at[first]), self.bit(0));
        }
        let last = first + self.rng.below(at.len() - first);
        let to = if at.len() > 1 && at[0] < at[1] { "to" } else { "downto" };
        let part = format!("{name}({} {to} {})", at[first], at[last]);
        S::Signal(from + first, part, self.array(last - first + 1, 0))
    }

    fn body(&mut self, t: usize, ty: usize, depth: usize) -> Vec<S> {
        let mut out = Vec::new();
        for _ in 0..1 + self.rng.below(2) {
            let next = match self.rng.below(if depth < 2 { 8 } else { 5 }) {
                0 if self.variable == Some(None) => S::Variable(self.bit(0)),
                0 if self.variable.is_some() => S::Variable(self.array(4, 0)),
                5 | 6 => {
                    let c = self.condition(0);
                    let no = if self.rng.below(2) == 0 { Vec::new() } else { self.body(t, ty, depth + 1) };
                    S::If(c, self.body(t, ty, depth + 1), no)
                }
                7 => {
                    let arms = (0..2).map(|v| (v, self.body(t, ty, depth + 1)));
                    let arms = arms.collect();
                    S::Case(arms, self.body(t, ty, depth + 1))
                }
                _ => self.assigned(t, ty),
            };
            out.push(next);
        }
        out
    }

    fn process(&mut self, t: usize, ty: usize) -> (Vec<S>, String) {
        self.variable = [None, Some(None), Some(Some(4))][self.rng.below(3)];
        let mut body = Vec::new();
        let mut declared = String::new();
        if let Some(of) = self.variable.take() {
            let first = if of.is_none() { self.bit(0) } else { self.array(4, 0) };
            body.push(S::Variable(first));
            let ty = if of.is_none() { "std_logic" } else { "std_logic_vector(3 downto 0)" };
            declared = format!("variable m : {ty};\n");
            self.variable = Some(of);
        }
        body.push(S::Signal(0, format!("t{t}"), self.value(ty)));
        body.extend(self.body(t, ty, 0));
        self.variable = None;
        let mut text = format!("process (all)\n{declared}begin\n");
        write(&body, &mut text);
        text.push_str("end process;\n");
        (body, text)
    }

    fn assignment(&mut self, t: usize, ty: usize) -> (Vec<S>, String) {
        let name = format!("t{t}");
        let mut list = vec![S::Signal(0, name.clone(), self.value(ty))];
        let last = |list: &[S]| match &list[0] {
            S::Signal(_, _, v) => v.text(),
            _ => unreachable!(),
        };
        let mut text = last(&list);
        if self.rng.below(3) == 0 {
            let mut arms = Vec::new();
            let mut head = format!("with i select {name} <= ");
            for v in 0..1 + self.rng.below(3) as i64 {
                let value = vec![S::Signal(0, name.clone(), self.value(ty))];
                let _ = write!(head, "{} when {v}, ", last(&value));
                arms.push((v, value));
            }
            return (vec![S::Case(arms, list)], format!("{head}{text} when others;\n"));
        }
        for _ in 0..1 + self.rng.below(3) {
            let (c, v) = (self.condition(0), self.value(ty));
            text = format!("{} when {} else {text}", v.text(), c.text());
            list = vec![S::If(c, vec![S::Signal(0, name.clone(), v)], list)];
        }
        (list, format!("{name} <= {text};\n"))
    }
}

/// What the items drive is what the source does. `WORD_SEED` and
/// `WORD_TRISTATES` run others.
#[test]
fn drivers_are_high_impedance_where_their_source_is() {
    let count = number("WORD_TRISTATES", if cfg!(debug_assertions) { 150 } else { 1500 });
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0011);
    let inputs: Vec<u64> = (0..count).collect();
    let results = pool::map(&inputs, |i| format!("design {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let mut found: BTreeMap<String, usize> = BTreeMap::new();
        let types: Vec<usize> = (0..4).map(|_| rng.below(TYPES.len())).collect();
        let mut m = Maker { rng: &mut rng, variable: None };
        let mut list = Vec::new();
        for (t, ty) in types.iter().enumerate() {
            for _ in 0..1 + m.rng.below(2) {
                let (body, text) = match m.rng.below(2) {
                    0 => m.process(t, *ty),
                    _ => m.assignment(t, *ty),
                };
                list.push((t, body, text));
            }
        }
        let mut text = format!(
            "library ieee; use ieee.std_logic_1164.all;\nentity top is end entity;\n\
             architecture rtl of top is\n\
             type pair is record x : std_logic; w : std_logic_vector(3 downto 0); end record;\n\
             type list is array (0 to 1) of std_logic_vector(3 downto 0);\n\
             constant table : std_logic_vector(7 downto 0) := \"{TABLE}\";\n\
             function gate(x : std_logic; c : boolean) return std_logic is\n\
             begin\nif c then return x; end if;\nreturn 'Z';\nend function;\n\
             function gate(x : std_logic_vector; c : boolean) return std_logic_vector is\n\
             variable v : std_logic_vector(x'range) := (others => 'Z');\n\
             begin\nif c then v := x; end if;\nreturn v;\nend function;\n\
             signal en, oe, a : std_logic;\nsignal d : std_logic_vector(7 downto 0);\n\
             signal i : integer range 0 to 3;\nsignal unused : boolean;\n"
        );
        for (t, ty) in types.iter().enumerate() {
            let _ = writeln!(text, "signal t{t} : {};", TYPES[*ty].0);
        }
        text.push_str("begin\n");
        for (k, p) in list.iter().enumerate() {
            let _ = write!(text, "p{k} : {}", p.2);
        }
        text.push_str("end architecture;\n");

        let s = r.load(&[("t.vhd", "work", &text)]);
        let report = s.word(&ElabRequest::new("work", "top"), WordLimits::default()).unwrap();
        for (_, d) in &report.diagnostics {
            assert!(d.severity != Severity::Error, "{}\n{text}", d.message);
        }
        check_report(&report);
        let shown = || format!("{text}\n{}", dump::word(&report));
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let objects = || (0..).map(ObjectId).zip(&d.unit.objects);
        // The values that each element of a process has had, 'Z' and others.
        let mut had: BTreeMap<(usize, String), [bool; 2]> = BTreeMap::new();
        let mut assigned: HashSet<(usize, String)> = HashSet::new();
        for p in &w.processes {
            let items = match &p.outcome {
                Outcome::Items(items) => items,
                // Two operands of a concatenation can be results of functions,
                // whose lengths the design does not tell.
                Outcome::Refused(r) => {
                    let message = &w.refusals[r.index()].message;
                    assert!(message.contains("'Z' in elements"), "{message}: {}", shown());
                    *found.entry("refused".into()).or_default() += 1;
                    continue;
                }
            };
            for i in items {
                let kind = match w.items[i.index()].kind {
                    ItemKind::Tristate { .. } => "three-state",
                    _ => "assign",
                };
                *found.entry(kind.into()).or_default() += 1;
            }
            *found.entry(format!("{} items", items.len())).or_default() += 1;
        }
        for _ in 0..40 {
            let mut level = || match rng.below(8) {
                0 => [0, 1, 5, 6, 7, 8][rng.below(6)],
                k => 2 + (k % 2) as i64,
            };
            let mut now = Now {
                en: level(),
                oe: level(),
                a: level(),
                d: (0..8).map(|_| level()).collect(),
                i: 0,
            };
            now.i = rng.below(4) as i64;
            let signals: HashMap<ObjectId, V> = objects()
                .filter_map(|(id, o)| {
                    let v = match o.name.as_str() {
                        "en" => V::Int(now.en),
                        "oe" => V::Int(now.oe),
                        "a" => V::Int(now.a),
                        "d" => super::from_ints(now.d.iter().copied()),
                        "i" => V::Int(now.i),
                        _ => return None,
                    };
                    Some((id, v))
                })
                .collect();
            let eval = Eval { d, w, signals: &signals, known: RefCell::default(), hold: None, states: &[] };
            for (p, outcome) in d.unit.processes.iter().zip(&w.processes) {
                let label = p.label.as_ref().unwrap().as_str();
                let k: usize = label[1..].parse().unwrap();
                let (t, body, _) = &list[k];
                let Outcome::Items(items) = &outcome.outcome else { continue };
                let runs = TYPES[types[*t]].1;
                let names: Vec<String> = (runs.iter())
                    .flat_map(|(field, at)| {
                        let field = field.replace(".x", ".0").replace(".w", ".1");
                        let of = move |i: &i64| format!("t{t}{field}({i})");
                        match at.is_empty() {
                            true => vec![of(&0).replace("(0)", "")],
                            false => at.iter().map(of).collect(),
                        }
                    })
                    .collect();
                let mut expected = vec![0; names.len()];
                run(body, &now, &mut Vec::new(), &mut expected);
                let mut driven: HashMap<String, i64> = HashMap::new();
                for i in items {
                    let item = &w.items[i.index()];
                    let value = |x| eval.expr(x).unwrap_or_else(|| panic!("an error: {}", shown()));
                    match &item.kind {
                        ItemKind::Assign { data } => {
                            let mut names = HashMap::new();
                            eval.driven(item, &value(*data), &mut names);
                            for (n, v) in names {
                                assigned.insert((k, n.clone()));
                                assert_eq!(driven.insert(n, v), None, "{}", shown());
                            }
                        }
                        ItemKind::Tristate { enable, data, off } => {
                            assert_eq!(*off, Off::HighImpedance, "{}", shown());
                            let is_on = value(*enable).int() == 1;
                            let mut names = HashMap::new();
                            eval.driven(item, &value(*data), &mut names);
                            for (n, v) in names {
                                assert!(!is_on || v != Z, "{n} is on with 'Z': {}", shown());
                                let v = if is_on { v } else { Z };
                                assert_eq!(driven.insert(n, v), None, "{}", shown());
                            }
                        }
                        _ => panic!("{}", shown()),
                    }
                }
                assert_eq!(driven.len(), names.len(), "{}", shown());
                for (name, v) in names.iter().zip(&expected) {
                    assert_eq!(driven.get(name), Some(v), "p{k} drives {name}: {}", shown());
                    had.entry((k, name.clone())).or_default()[usize::from(*v == Z)] = true;
                }
            }
        }
        for (of, had) in &had {
            assert!(*had != [true; 2] || !assigned.contains(of), "{of:?} is assigned: {}", shown());
        }
        found
    });
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for (k, n) in results.into_iter().flatten() {
        *found.entry(k).or_default() += n;
    }
    println!("{found:?}");
    let refused = found.get("refused").copied().unwrap_or(0) as u64;
    assert!(refused * 8 < count, "{found:?}");
    for kind in ["three-state", "assign", "1 items", "2 items", "3 items"] {
        assert!(found.get(kind).is_some_and(|n| *n as u64 * 4 > count), "{kind}: {found:?}");
    }
}
