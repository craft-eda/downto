//! Subprograms made from parts of the processes of [`super`] (WS-9).
//!
//! Statements become the body of a procedure and expressions that of a
//! function, each declared next to its call, so the process does what its
//! statements do and their model stays that of the process. A parameter has the
//! name of what is associated with it and hides that, so the text of the body
//! stays too. The rest of an iteration that `next` leaves becomes the rest of a
//! call that `return` leaves. The actual for a variable can be one of its other
//! names: an alias, and for an input a qualified expression or a conversion.
use crate::word::common::mutate::Rng;
use super::{INPUTS, Kind, PORT, SIGNALS, St, VARIABLES, compare, flow};
use crate::word::number;
use std::fmt::Write as _;

/// The subtypes that the functions return.
pub const TYPES: &str = "subtype bits1 is std_logic;\n\
     subtype bits2 is std_logic_vector(0 to 1);\nsubtype bits3 is std_logic_vector(5 downto 3);\n\
     subtype bits4 is std_logic_vector(4 to 7);\n\
     subtype turned2 is std_logic_vector(8 downto 7);\nsubtype turned3 is std_logic_vector(1 to 3);\n\
     subtype turned4 is std_logic_vector(3 downto 0);\n";

/// The signals that have edges.
const CLOCKS: [&str; 5] = ["c", "k", "b", "t", "v"];

pub struct Outline<'a> {
    pub rng: &'a mut Rng,
    pub count: usize,
}

/// Where a part of a process stands.
#[derive(Clone, Default)]
struct At {
    /// The number of loops around it.
    depth: usize,
    /// The depths of the loops around it whose parameters it can name.
    loops: Vec<usize>,
    /// The loop whose iteration is a call.
    body_of: Option<usize>,
}

/// What a call can be.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Procedure,
    Function,
}

/// Whether a jump of the statements leads out of them, but for those to the
/// next iteration of the loop at the depth `but`.
fn leaves(body: &[St], from: usize, but: Option<usize>) -> bool {
    body.iter().any(|s| match s {
        St::Jump { is_next, depth, .. } => *depth < from && !(*is_next && but == Some(*depth)),
        St::If(arms, otherwise) => {
            arms.iter().any(|a| leaves(&a.1, from, but)) || leaves(otherwise, from, but)
        }
        St::Loop { body, .. } => leaves(body, from, but),
        St::Case { arms, .. } => arms.iter().any(|a| leaves(&a.1, from, but)),
        _ => false,
    })
}

/// How many elements an index expression of a target selects.
fn elements(index: &super::Ex) -> usize {
    1 + usize::from(index.text.contains("to "))
}

/// Whether the name stands in the text.
fn has(text: &str, name: &str) -> bool {
    let is_part = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
    text.match_indices(name).any(|(i, _)| {
        let after = &text[i + name.len()..];
        !text[..i].ends_with(|c: char| is_part(c) || c == '.')
            && !after.starts_with(|c: char| c.is_alphanumeric() || c == '_')
            && !(name.len() == 1 && text[..i].ends_with('\'') && after.starts_with('\''))
    })
}

impl Outline<'_> {
    /// The statements, with what is declared for them added to `decls`.
    pub fn show(&mut self, body: &[St], decls: &mut String) -> String {
        let mut out = String::new();
        self.list(body, &At::default(), decls, &mut out);
        out
    }

    fn list(&mut self, body: &[St], at: &At, decls: &mut String, out: &mut String) {
        let mut rest = body;
        while !rest.is_empty() {
            let count = 1 + self.rng.below(rest.len());
            let (some, more) = rest.split_at(count);
            rest = more;
            let is_call = self.rng.below(3) == 0 && !leaves(some, at.depth, None);
            if !is_call {
                some.iter().for_each(|s| self.one(s, at, decls, out));
                continue;
            }
            let own = At { body_of: None, ..at.clone() };
            self.procedure(some, &own, decls, out);
        }
    }

    fn procedure(&mut self, body: &[St], at: &At, decls: &mut String, out: &mut String) {
        let (mut own, mut text) = (String::new(), String::new());
        self.list(body, at, &mut own, &mut text);
        if self.rng.below(3) == 0 {
            text.push_str("return;\nx := 'U';\n");
        }
        let (name, head, call) = self.head(Class::Procedure, &format!("{own}{text}"), at, decls);
        let _ = write!(decls, "procedure {name}{head} is\n{own}begin\n{text}end procedure;\n");
        let _ = writeln!(out, "{name}{call};");
    }

    /// Another name of the variable `name`, or an expression with its value.
    fn other_name(&mut self, class: Class, name: &str, decls: &mut String) -> String {
        let mut text = name.to_owned();
        for _ in 0..self.rng.below(3) {
            text = match self.rng.below(4) {
                1 if class == Class::Function => match name {
                    "x" => format!("std_logic'({text})"),
                    "z" => format!("std_logic_vector'({text})"),
                    "m" => format!("pair'({text})"),
                    _ => format!("integer'({text})"),
                },
                2 if class == Class::Function && name == "z" => format!("std_logic_vector({text})"),
                2 if class == Class::Function && name == "n" => format!("integer({text})"),
                3 if class == Class::Function => format!("({text})"),
                // An alias is that of a name.
                _ if text.contains('(') => text,
                _ => {
                    self.count += 1;
                    let alias = format!("o{}", self.count);
                    let _ = writeln!(decls, "alias {alias} is {text};");
                    alias
                }
            };
        }
        text
    }

    /// The name of a subprogram, its parameters and the actuals. What these
    /// need is added to `decls`.
    fn head(
        &mut self,
        class: Class,
        text: &str,
        at: &At,
        decls: &mut String,
    ) -> (String, String, String) {
        self.count += 1;
        let own = self.count;
        // The parameters, their names and the actuals.
        let mut list: Vec<(String, String, String)> = Vec::new();
        for d in &at.loops {
            let name = format!("j{d}");
            if has(text, &name) {
                list.push((format!("{name} : integer"), name.clone(), name));
            }
        }
        for (k, (name, mark, ..)) in SIGNALS.iter().enumerate() {
            let alias = [("y0", "y0a"), ("y1", "y1b")].iter().any(|a| a.0 == *name && has(text, a.1));
            if self.rng.below(2) == 0 || !has(text, name) || alias || text.contains("'stable") {
                continue;
            }
            // A call in the text can need the signal.
            let is_signal = CLOCKS.contains(name) || text.contains(&format!("signal {name} "));
            let head = match k {
                _ if k < INPUTS && (is_signal || self.rng.below(2) == 0) => {
                    format!("signal {name} : in {mark}")
                }
                _ if k < INPUTS => format!("{name} : {mark}"),
                _ if class == Class::Function || k == PORT => continue,
                // Any part of it can be read in an index or a value.
                _ => format!("signal {name} : inout {mark}"),
            };
            list.push((head, (*name).to_owned(), (*name).to_owned()));
        }
        for (name, mark, _) in VARIABLES {
            if self.rng.below(2) == 0 || !has(text, name) || name == "z" && has(text, "za") {
                continue;
            }
            let head = match class {
                Class::Procedure => format!("variable {name} : inout {mark}"),
                Class::Function => format!("{name} : {mark}"),
            };
            let actual = self.other_name(class, name, decls);
            list.push((head, name.to_owned(), actual));
        }
        let name = format!("q{own}");
        if list.is_empty() {
            return (name, String::new(), String::new());
        }
        let head: Vec<_> = list.iter().map(|p| p.0.as_str()).collect();
        let head = format!("({})", head.join("; "));
        let is_named = self.rng.below(3) == 0;
        let mut call: Vec<String> = list.into_iter().map(|(_, p, a)| match is_named {
            true => format!("{p} => {a}"),
            false => a,
        }).collect();
        if is_named {
            call.reverse();
        }
        (name, head, format!("({})", call.join(", ")))
    }

    /// The expression, or a call of a function that returns it.
    fn value(&mut self, text: &str, ty: &str, at: &At, decls: &mut String) -> String {
        if self.rng.below(3) > 0 {
            return text.to_owned();
        }
        let (name, head, call) = self.head(Class::Function, text, at, decls);
        if ["bits2", "bits3", "bits4"].contains(&ty) && self.rng.below(3) == 0 {
            // One value with either of two index ranges.
            let turned = ty.replace("bits", "turned");
            let _ = write!(
                decls,
                "impure function {name}{head} return std_logic_vector is\n\
                 constant here : {ty} := {text};\nconstant there : {turned} := {text};\nbegin\n\
                 if here(here'left) = '1' then\nreturn here;\nend if;\nreturn there;\nend function;\n"
            );
            return format!("{name}{call}");
        }
        let body = match (ty, self.rng.below(3)) {
            ("boolean", 0) => format!("if {text} then\nreturn true;\nend if;\nreturn false;\n"),
            ("boolean", _) => format!("return {text};\n"),
            (_, 0) => format!("for l in 0 to 2 loop\nif l = 1 then\nreturn {text};\nend if;\nend loop;\n"),
            _ => format!("return {text};\n"),
        };
        let _ = write!(decls, "impure function {name}{head} return {ty} is\nbegin\n{body}end function;\n");
        format!("{name}{call}")
    }

    fn one(&mut self, s: &St, at: &At, decls: &mut String, out: &mut String) {
        match s {
            St::Assign { at: places, index, values, .. } => {
                let count = index.as_ref().map_or(places.len(), elements);
                let mut text = String::new();
                super::show(std::slice::from_ref(s), &mut text);
                let head = text[..text.find(" <= ").unwrap()].to_owned();
                let _ = write!(out, "{head} <= ");
                for (k, (v, c)) in values.iter().enumerate() {
                    let v = self.value(&v.text, &format!("bits{count}"), at, decls);
                    let _ = write!(out, "{}{v}", if k > 0 { " else " } else { "" });
                    if let Some(c) = c {
                        let _ = write!(out, " when {}", self.value(&c.text, "boolean", at, decls));
                    }
                }
                out.push_str(";\n");
            }
            St::Variable { name, at: places, index, value, .. } => {
                let count = index.as_ref().map_or(places.len(), elements);
                let ty = match *name {
                    "m" => "pair".to_owned(),
                    "n" => "integer".to_owned(),
                    _ => format!("bits{count}"),
                };
                let value = self.value(&value.text, &ty, at, decls);
                let index = index.as_ref().map_or(String::new(), |x| format!("({})", x.text));
                let _ = writeln!(out, "{name}{index} := {value};");
            }
            St::If(arms, otherwise) => {
                for (k, (c, body)) in arms.iter().enumerate() {
                    let c = self.value(&c.text, "boolean", at, decls);
                    let _ = writeln!(out, "{} {c} then", ["if", "elsif"][k.min(1)]);
                    self.list(body, at, decls, out);
                }
                if !otherwise.is_empty() {
                    out.push_str("else\n");
                    self.list(otherwise, at, decls, out);
                }
                out.push_str("end if;\n");
            }
            St::Jump { is_next, depth, condition, .. } if at.body_of == Some(*depth) && *is_next => {
                match condition {
                    None => out.push_str("return;\n"),
                    Some(c) => {
                        let c = self.value(&c.text, "boolean", at, decls);
                        let _ = writeln!(out, "if {c} then\nreturn;\nend if;");
                    }
                }
            }
            St::Loop { depth, pace, body, .. } => {
                let mut own = At { depth: depth + 1, ..at.clone() };
                if let flow::Pace::For { .. } = pace {
                    own.loops.push(*depth);
                }
                let mut text = String::new();
                if self.rng.below(2) == 0 && !leaves(body, depth + 1, Some(*depth)) {
                    own.body_of = Some(*depth);
                    self.procedure(body, &own, decls, &mut text);
                } else {
                    self.list(body, &own, decls, &mut text);
                }
                flow::show_loop(s, &text, out);
            }
            St::Case { matching, select: None, selector, arms } => {
                let mark = if *matching { "?" } else { "" };
                let _ = writeln!(out, "case{mark} {} is", selector.text);
                for (c, body) in arms {
                    let _ = writeln!(out, "when {} =>", c.text);
                    self.list(body, at, decls, out);
                }
                let _ = writeln!(out, "end case{mark};");
            }
            s => super::show(std::slice::from_ref(s), out),
        }
    }
}

/// The items of a process that calls subprograms drive in every cycle what the
/// statements and expressions do that these were made from (WS-2, WS-9).
/// `WORD_SEED`, `WORD_CALLS` and `WORD_CYCLES` run others.
#[test]
fn calls_change_what_their_source_does() {
    let count = number("WORD_CALLS", if cfg!(debug_assertions) { 150 } else { 1500 });
    let (forms, latches, stores, edges) = compare(count, Kind::Calls);
    let items: usize = forms.values().map(|f| f.0).sum();
    assert!(forms.values().all(|f| f.0 > 0), "{forms:?}");
    assert!(latches as u64 * 20 > count && stores as u64 * 50 > count);
    assert!(items as u64 * 4 > count && edges > items, "{items} of {count} have items");
}
