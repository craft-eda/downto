//! Processes and statements as text.
use super::{Text, mode, type_ref, unknown};
use crate::design::{
    Body, Bounds, Delay, ExprId, ObjectId, ParameterClass, Process, ProcessOrigin, Scheme, Scope,
    Sensitivity, StmtId, StmtKind, Subprogram, SubprogramKind, TypeId, WaveformElement,
};
use std::fmt::Write as _;

/// How far in the text of a statement begins at most: that of statements
/// nested deeper does not move on.
const INDENT: usize = 80;

/// A piece of the text of a list of statements.
enum Line {
    Stmt(StmtId, usize),
    Text(String, usize),
}

impl Text<'_> {
    /// A process with its statements, each two spaces further in than what
    /// it lies in.
    pub(super) fn process(&self, p: &Process, out: &mut String) {
        let mut text = String::from("process");
        if let Some(l) = &p.label {
            let _ = write!(text, " {l}");
        }
        let origin = match p.origin {
            ProcessOrigin::Process => "process",
            ProcessOrigin::Assignment => "assignment",
            ProcessOrigin::Call => "call",
            ProcessOrigin::Assertion => "assertion",
            ProcessOrigin::Psl => "PSL directive",
        };
        let _ = write!(text, " in block {}: ", p.region.0);
        if p.postponed {
            text.push_str("postponed ");
        }
        text.push_str(origin);
        let names = |v: &[ExprId]| match v {
            [] => "nothing".to_owned(),
            v => {
                let v: Vec<String> = v.iter().map(|e| self.expr(*e)).collect();
                v.join(", ")
            }
        };
        match &p.sensitivity {
            Sensitivity::None => {}
            Sensitivity::List(v) => {
                let _ = write!(text, " on list {}", names(v));
            }
            Sensitivity::Inferred(v) => {
                let _ = write!(text, " on {}", names(v));
            }
        }
        if !p.also.is_empty() {
            let _ = write!(text, "; also {}", names(&p.also));
        }
        let place = self.place(self.unit.span(p.span));
        let _ = writeln!(out, "  {text} at {place}");
        for o in &p.locals {
            self.object(&self.unit.unit.objects[o.index()], "    ", out);
        }
        self.statements(&p.body, out);
    }

    /// A subprogram for one call shape, as a process is printed.
    pub(super) fn callee(&self, i: usize, s: &Subprogram, out: &mut String) {
        let (word, result) = match &s.kind {
            SubprogramKind::Function { pure: true, result } => ("function", Some(result)),
            SubprogramKind::Function { result, .. } => ("impure function", Some(result)),
            SubprogramKind::Procedure => ("procedure", None),
        };
        let name = self.unit.unit.expanded_name(s.declaration);
        let mut text = format!("subprogram {i}: {word} {name}");
        if let Some(r) = result {
            let _ = write!(text, " return {}", type_ref(r));
        }
        let _ = match s.within {
            None => Ok(()),
            Some(Scope::Region(r)) => write!(text, " in block {}", r.0),
            Some(Scope::Process(p)) => write!(text, " in process {}", p.0),
            Some(Scope::Subprogram(s)) => write!(text, " in subprogram {}", s.0),
        };
        let _ = writeln!(out, "  {text} at {}", self.place(self.unit.span(s.span)));
        for p in &s.parameters {
            let o = &self.unit.unit.objects[p.object.index()];
            let class = match p.class {
                ParameterClass::Constant => "constant",
                ParameterClass::Signal => "signal",
                ParameterClass::Variable => "variable",
                ParameterClass::File => "file",
            };
            let mode = p.mode.map_or(String::new(), |m| format!(" {}", mode(m)));
            let mut text = format!("parameter {} : {class}{mode} {}", o.name, type_ref(&o.ty));
            if let Some(v) = &p.value {
                let _ = write!(text, " = {}", self.value(v, o.ty.known().copied()));
            }
            let _ = writeln!(out, "    {text} at {}", self.place(self.unit.span(o.span)));
        }
        for o in &s.locals {
            self.object(&self.unit.unit.objects[o.index()], "    ", out);
        }
        match &s.body {
            Body::Statements(list) => self.statements(list, out),
            Body::Foreign(v) => {
                let _ = writeln!(out, "    foreign {v:?}");
            }
            Body::Unknown(u) => {
                let _ = writeln!(out, "    {}", unknown(*u));
            }
        }
    }

    fn statements(&self, list: &[StmtId], out: &mut String) {
        // What is left to print, the next last.
        let mut todo: Vec<Line> = list.iter().rev().map(|s| Line::Stmt(*s, 4)).collect();
        while let Some(line) = todo.pop() {
            let (id, indent) = match line {
                Line::Stmt(id, indent) => (id, indent),
                Line::Text(s, indent) => {
                    let indent = indent.min(INDENT);
                    let _ = writeln!(out, "{:indent$}{s}", "");
                    continue;
                }
            };
            let s = &self.unit.unit.stmts[id.index()];
            let mut below = Vec::new();
            let mut text = s.label.as_ref().map_or(String::new(), |l| format!("{l}: "));
            text.push_str(&self.statement(&s.kind, indent, &mut below));
            let indent = indent.min(INDENT);
            let _ = writeln!(out, "{:indent$}{text}", "");
            todo.extend(below.into_iter().rev());
        }
    }

    /// The first line of a statement that begins at `indent`, with what
    /// stands `below` it.
    fn statement(&self, kind: &StmtKind, indent: usize, below: &mut Vec<Line>) -> String {
        let inner = |v: &[StmtId], below: &mut Vec<Line>| {
            below.extend(v.iter().map(|s| Line::Stmt(*s, indent + 2)));
        };
        let with = |text: String, parts: &[(&str, Option<ExprId>)]| {
            parts.iter().fold(text, |mut text, (word, x)| {
                if let Some(x) = x {
                    let _ = write!(text, " {word} {}", self.typed(*x));
                }
                text
            })
        };
        let mode = |effective: bool| if effective { "in" } else { "out" };
        match kind {
            StmtKind::Null => "null".into(),
            StmtKind::Wait {
                on,
                also,
                until,
                timeout,
            } => {
                let mut text = "wait".to_owned();
                for (word, list) in [(" on", on), ("; also", also)] {
                    if !list.is_empty() {
                        let list: Vec<String> = list.iter().map(|e| self.expr(*e)).collect();
                        let _ = write!(text, "{word} {}", list.join(", "));
                    }
                }
                if !also.is_empty() {
                    text.push(';');
                }
                with(text, &[("until", *until), ("for", *timeout)])
            }
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                let text = format!("assert {}", self.typed(*condition));
                with(text, &[("report", *report), ("severity", *severity)])
            }
            StmtKind::Report { message, severity } => {
                let text = format!("report {}", self.typed(*message));
                with(text, &[("severity", *severity)])
            }
            StmtKind::SignalAssign {
                target,
                delay,
                waveform,
            } => self.assignment(*target, *delay, waveform),
            StmtKind::Force {
                target,
                effective,
                value,
            } => format!(
                "{} <= force {} {}",
                self.expr(*target),
                mode(*effective),
                self.typed(*value)
            ),
            StmtKind::Release { target, effective } => {
                format!("{} <= release {}", self.expr(*target), mode(*effective))
            }
            StmtKind::VariableAssign { target, value } => {
                format!("{} := {}", self.expr(*target), self.typed(*value))
            }
            StmtKind::Call(c) => format!("call {}", self.called(c)),
            StmtKind::If {
                branches,
                otherwise,
            } => {
                let mut text = String::new();
                for (i, b) in branches.iter().enumerate() {
                    let condition = self.typed(b.condition);
                    if i == 0 {
                        text = format!("if {condition}");
                    } else {
                        below.push(Line::Text(format!("elsif {condition}"), indent));
                    }
                    inner(&b.body, below);
                }
                if !otherwise.is_empty() {
                    below.push(Line::Text("else".into(), indent));
                    inner(otherwise, below);
                }
                text
            }
            StmtKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                let t = self.unit.unit.exprs[selector.index()].ty.known().copied();
                for a in alternatives {
                    let text = format!("when {}", self.alternative(&a.choices, t));
                    below.push(Line::Text(text, indent + 2));
                    below.extend(a.body.iter().map(|s| Line::Stmt(*s, indent + 4)));
                }
                let word = if *matching { "case?" } else { "case" };
                format!("{word} {}", self.typed(*selector))
            }
            StmtKind::Loop { scheme, body } => {
                inner(body, below);
                match scheme {
                    Scheme::Forever => "loop".into(),
                    Scheme::While(c) => format!("while {} loop", self.typed(*c)),
                    Scheme::For { parameter, range } => self.for_loop(*parameter, range),
                }
            }
            StmtKind::Next { outward, condition } => {
                with(format!("next {outward}"), &[("when", *condition)])
            }
            StmtKind::Exit { outward, condition } => {
                with(format!("exit {outward}"), &[("when", *condition)])
            }
            StmtKind::Return { value } => with("return".into(), &[("value", *value)]),
            StmtKind::Unknown(u) => unknown(*u),
        }
    }

    fn for_loop(&self, parameter: ObjectId, range: &Bounds) -> String {
        let o = &self.unit.unit.objects[parameter.index()];
        let t: Option<TypeId> = o.ty.known().copied();
        let place = self.place(self.unit.span(o.span));
        format!(
            "for {} : {} in {} loop at {place}",
            o.name,
            type_ref(&o.ty),
            self.range(range, t),
        )
    }

    fn assignment(&self, target: ExprId, delay: Delay, waveform: &[WaveformElement]) -> String {
        let mut text = format!("{} <= ", self.expr(target));
        match delay {
            Delay::Transport => text.push_str("transport "),
            Delay::Inertial { reject: Some(t) } => {
                let _ = write!(text, "reject {} inertial ", self.expr(t));
            }
            Delay::Inertial { reject: None } => {}
        }
        if waveform.is_empty() {
            text.push_str("unaffected");
        }
        for (i, w) in waveform.iter().enumerate() {
            if i > 0 {
                text.push_str(", ");
            }
            match w.value {
                Some(v) => text.push_str(&self.typed(v)),
                None => text.push_str("null"),
            }
            if let Some(t) = w.after {
                let _ = write!(text, " after {}", self.expr(t));
            }
        }
        text
    }
}
