//! Processes and statements as text.
use super::{Text, unknown};
use crate::design::{
    Delay, ExprId, Process, ProcessOrigin, Sensitivity, StmtId, StmtKind, WaveformElement,
};
use std::fmt::Write as _;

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
        let place = self.place(self.unit.span(p.span));
        let _ = writeln!(out, "  {text} at {place}");
        self.statements(&p.body, out);
    }

    fn statements(&self, list: &[StmtId], out: &mut String) {
        // What is left to print, the next last.
        let mut todo: Vec<Line> = list.iter().rev().map(|s| Line::Stmt(*s, 4)).collect();
        while let Some(line) = todo.pop() {
            let (id, indent) = match line {
                Line::Stmt(id, indent) => (id, indent),
                Line::Text(s, indent) => {
                    let _ = writeln!(out, "{:indent$}{s}", "");
                    continue;
                }
            };
            let mut below = Vec::new();
            let inner = |v: &[StmtId], below: &mut Vec<Line>| {
                below.extend(v.iter().map(|s| Line::Stmt(*s, indent + 2)));
            };
            let text = match &self.unit.unit.stmts[id.index()].kind {
                StmtKind::SignalAssign {
                    target,
                    delay,
                    waveform,
                } => self.assignment(*target, *delay, waveform),
                StmtKind::If {
                    branches,
                    otherwise,
                } => {
                    for (i, b) in branches.iter().enumerate() {
                        let word = if i == 0 { "if" } else { "elsif" };
                        let text = format!("{word} {}", self.typed(b.condition));
                        below.push(Line::Text(text, indent));
                        inner(&b.body, &mut below);
                    }
                    if !otherwise.is_empty() {
                        below.push(Line::Text("else".into(), indent));
                        inner(otherwise, &mut below);
                    }
                    todo.extend(below.into_iter().rev());
                    continue;
                }
                StmtKind::Case {
                    matching,
                    selector,
                    alternatives,
                } => {
                    for a in alternatives {
                        let t = self.unit.unit.exprs[selector.index()].ty.known().copied();
                        let text = format!("when {}", self.alternative(&a.choices, t));
                        below.push(Line::Text(text, indent + 2));
                        below.extend(a.body.iter().map(|s| Line::Stmt(*s, indent + 4)));
                    }
                    let word = if *matching { "case?" } else { "case" };
                    format!("{word} {}", self.typed(*selector))
                }
                StmtKind::Unknown(u) => unknown(*u),
                other => format!("{other:?}"),
            };
            let _ = writeln!(out, "{:indent$}{text}", "");
            todo.extend(below.into_iter().rev());
        }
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
