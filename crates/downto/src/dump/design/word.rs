//! The words of a design as text.
use super::expr::{Piece, dynamic, text};
use super::{Text, scalar, static_range, top};
use crate::design::{self, Bounds, Elements, ExprId, Known, SpanId, TypeId, TypeKind, Value};
use crate::word::{
    Alternative, Arm, Assignment, Associated, Delay, Driven, EdgeDirection, ExprKind, FORMAT,
    Initial, Item, ItemKind, Mechanism, Merge, Off, Outcome, Refusal, Refused, Rule, Signal,
    Source, Start, Step, Target, VERSION, WordReport, WordUnit, shown,
};
use std::fmt::Write as _;

/// The most elements of a value that is printed at each of its uses.
const ELEMENTS: usize = 64;

/// Print the words of `report` as text, for people to read: its layout can
/// change without a new version. A unit begins with the tables of the design
/// as [`design`](super::design()) prints them. An expression with several
/// users is printed once, as `expr N`.
///
/// ```text
/// downto-word 2
/// downto-design 6
/// top: work.top(rtl)
/// unit 0: work.top(rtl)
///   ...
///   expr 2 : type 1 = (a and b)
///   process p in block 0 at t.vhd:180..181: items 0, 1
///     item 0: assign y : type 1, start run, from t.vhd:180..181
///       data: expr 2
///     item 1: assign z(3 downto 0) : type 4, start run, from t.vhd:180..181
///       data: select (s = '1'): expr 2, else c
///   process in block 0 at t.vhd:190..191: refused (delay) at t.vhd:195..196:
///   the waveform has 2 elements
///     without item: x
///   signal <u1.a> in block 0 for instance 0 connection 0 at t.vhd:170..175: anonymous
///     assign <u1.a> : type 1, start run, from t.vhd:170..175
///       data: expr 2
///   sources of x: process 1; unresolved
///   sources of y: item 0, block 1 connection 0; by work.p.wired[work.p.bits return std.standard.bit]
///     0: '0', '0' to 0, '1' to 1
///     1: '1', '0' '1' to 1
///   sources of z: item 1; elements resolved
/// ```
pub fn word(report: &WordReport) -> String {
    let d = &report.design;
    let mut out = format!(
        "{FORMAT} {VERSION}\n{} {}\n",
        design::FORMAT,
        design::VERSION
    );
    top(d, &mut out);
    for (i, (u, w)) in d.units.iter().zip(&report.units).enumerate() {
        let _ = writeln!(out, "unit {i}: {}", u.name());
        let text = Text {
            design: d,
            unit: u,
            added: &w.types,
        };
        text.tables(&mut out);
        for (i, t) in w.types.iter().enumerate() {
            let _ = writeln!(out, "  type {}: {}", u.unit.types.len() + i, text.ty(t));
        }
        // The words name the anonymous signals as they do the other objects.
        let with_anonymous = (!w.anonymous.is_empty()).then(|| {
            let mut u = u.clone();
            let objects = w.anonymous.iter().map(|a| a.object.clone());
            std::sync::Arc::make_mut(&mut u.unit)
                .objects
                .extend(objects);
            u
        });
        let text = Text {
            unit: with_anonymous.as_ref().unwrap_or(u),
            ..text
        };
        let shared = shared(w);
        Words {
            text,
            words: w,
            shared,
        }
        .unit(&mut out);
    }
    out
}

/// Which expressions are printed once and named by their users: those with
/// several and with more than a name or a short value.
fn shared(w: &WordUnit) -> Vec<bool> {
    let mut users = vec![0u32; w.exprs.len()];
    let mut below = Vec::new();
    w.exprs.iter().for_each(|e| e.kind.operands(&mut below));
    w.items.iter().for_each(|i| i.operands(&mut below));
    for a in &w.anonymous {
        if let Assignment::Items(items) = &a.outcome {
            items.iter().for_each(|i| i.operands(&mut below));
        }
    }
    for e in below {
        users[e.index()] = users[e.index()].saturating_add(1);
    }
    let long = |k: &ExprKind| match k {
        ExprKind::State(_) | ExprKind::Hold => false,
        ExprKind::Design(design::ExprKind::Object(_) | design::ExprKind::Global(_)) => false,
        ExprKind::Design(design::ExprKind::Value(v)) => match v {
            Value::Integer(_) | Value::Real(_) | Value::Null => false,
            Value::Array(a) => match &a.elements {
                Elements::Positions(v) => v.len() > ELEMENTS,
                Elements::Integers(v) => v.len() > ELEMENTS,
                Elements::Reals(v) => v.len() > ELEMENTS,
                Elements::Values(_) => true,
            },
            Value::Record(_) => true,
        },
        _ => true,
    };
    let exprs = w.exprs.iter().zip(users);
    exprs.map(|(e, n)| n > 1 && long(&e.kind)).collect()
}

/// The text of the words of one unit.
struct Words<'a> {
    text: Text<'a>,
    words: &'a WordUnit,
    shared: Vec<bool>,
}

impl Words<'_> {
    fn unit(&self, out: &mut String) {
        let u = &self.text.unit.unit;
        for (i, s) in self.words.states.iter().enumerate() {
            let _ = writeln!(
                out,
                "  state {i}: variable {} of process {} : type {} at {}",
                shown(u, Driven::Object(s.variable), &s.part),
                s.process.0,
                s.ty.0,
                self.place(s.span)
            );
        }
        for (i, e) in self.words.exprs.iter().enumerate() {
            if self.shared[i] {
                let id = ExprId(i as u32);
                let _ = writeln!(out, "  expr {i} : type {} = {}", e.ty.0, self.expr(id));
            }
        }
        for (p, w) in u.processes.iter().zip(&self.words.processes) {
            let label = p.label.as_ref().map_or(String::new(), |l| format!(" {l}"));
            let _ = write!(
                out,
                "  process{label} in block {} at {}: ",
                p.region.0,
                self.place(p.span)
            );
            match &w.outcome {
                Outcome::Items(items) if items.is_empty() => out.push_str("no items\n"),
                Outcome::Items(items) => {
                    let list: Vec<String> = items.iter().map(|i| i.0.to_string()).collect();
                    let _ = writeln!(out, "items {}", list.join(", "));
                    for e in &w.early {
                        let _ = writeln!(
                            out,
                            "    read before assigned: {} at {}, assigned at {}",
                            shown(u, Driven::Object(e.variable), &[]),
                            self.place(e.read),
                            self.place(e.assigned)
                        );
                    }
                    for i in items {
                        let number = format!("item {}: ", i.0);
                        self.item(&number, &self.words.items[i.index()], out);
                    }
                }
                Outcome::Refused(r) => self.refusal(&self.words.refusals[r.index()], out),
            }
            for a in &w.assertions {
                let _ = writeln!(out, "    left out: assertion at {}", self.place(*a));
            }
        }
        for a in &self.words.anonymous {
            let of = match a.of {
                Associated::Block { region, connection } => {
                    format!("block {} connection {connection}", region.0)
                }
                Associated::Instance {
                    instance,
                    connection,
                } => format!("instance {} connection {connection}", instance.0),
            };
            let _ = write!(
                out,
                "  signal {} in block {} for {of} at {}: ",
                a.object.name,
                a.object.region.0,
                self.place(a.object.span)
            );
            match &a.outcome {
                Assignment::Items(items) => {
                    out.push_str("anonymous\n");
                    items.iter().for_each(|i| self.item("", i, out));
                }
                Assignment::Refused(r) => self.refusal(&self.words.refusals[r.index()], out),
            }
        }
        for s in &self.words.signals {
            self.signal(s, out);
        }
        for r in &self.words.refusals {
            let _ = match r.of {
                Refused::Process(_) | Refused::Anonymous(_) => continue,
                Refused::Signal(s) => write!(out, "  signal {}: ", shown(u, s, &[])),
                Refused::Instance(i) => write!(out, "  instance {}: ", i.0),
                Refused::Block(r) => write!(out, "  block {}: ", r.0),
            };
            self.refusal(r, out);
        }
        for p in &self.words.pending {
            let _ = writeln!(out, "  not yet emitted: {} ({})", p.word(), p.requirement());
        }
    }

    /// The sources of a signal, and what its functions give for them.
    fn signal(&self, s: &Signal, out: &mut String) {
        let one = |s: &Source| match s {
            Source::Item(i) => format!("item {}", i.0),
            Source::Process(p) => format!("process {}", p.0),
            Source::Block { region, connection } => {
                format!("block {} connection {connection}", region.0)
            }
            Source::Instance {
                instance,
                connection,
            } => format!("instance {} connection {connection}", instance.0),
            Source::External { instance, by } => format!("external in {instance} by {by}"),
            Source::Unknown => "unknown".to_owned(),
        };
        let mut list: Vec<String> = s.sources.iter().map(one).collect();
        for (is_forced, what) in [
            (s.forced.driving, "driving value forced"),
            (s.forced.effective, "effective value forced"),
        ] {
            if is_forced {
                list.push(what.to_owned());
            }
        }
        let u = &self.text.unit.unit;
        let ty = match s.signal {
            Driven::Object(o) => u.objects[o.index()].ty.known(),
            Driven::Global(g) => u.globals[g.index()].ty.known(),
            Driven::State(_) => None,
        };
        let mut functions = Vec::new();
        let _ = writeln!(
            out,
            "  sources of {}: {}; {}",
            shown(u, s.signal, &[]),
            list.join(", "),
            self.rule(&s.resolution, ty.copied(), &mut functions)
        );
        for (ty, values, merges) in functions {
            for (i, m) in merges.iter().enumerate() {
                let value = (m.value.as_ref()).map_or("nothing".into(), |v| self.value(v, ty));
                let _ = write!(out, "    {i}: {value}");
                // The sources that lead to one entry stand together.
                let mut order: Vec<u32> = Vec::new();
                order.extend(m.next.iter().flatten());
                order.sort_unstable();
                order.dedup();
                for to in order {
                    let from = m.next.iter().zip(values);
                    let from = from.filter(|(n, _)| **n == Some(to));
                    let from: Vec<String> = from.map(|(_, v)| self.value(v, ty)).collect();
                    let _ = write!(out, ", {} to {to}", from.join(" "));
                }
                out.push('\n');
            }
        }
    }

    /// A rule in words. The functions in it are added to `functions`.
    fn rule<'w>(
        &self,
        r: &'w Rule,
        ty: Option<TypeId>,
        functions: &mut Vec<(Option<TypeId>, &'w [Value], &'w [Merge])>,
    ) -> String {
        let kind = ty.map(|t| &self.text.entry(t).kind);
        match r {
            Rule::Unresolved => "unresolved".to_owned(),
            Rule::Resolved => "resolved".to_owned(),
            Rule::Function {
                function,
                values,
                merges,
            } => {
                functions.push((ty, values, merges));
                format!("by {}", self.text.unit.unit.expanded_name(*function))
            }
            Rule::Elements(r) => {
                let ty = match kind {
                    Some(TypeKind::Array { element, .. }) => Some(*element),
                    _ => None,
                };
                format!("elements {}", self.rule(r, ty, functions))
            }
            Rule::Fields(list) => {
                let of = |i: usize| match kind {
                    Some(TypeKind::Record { fields }) => fields.get(i).map(|f| f.ty),
                    _ => None,
                };
                let list = list.iter().enumerate();
                let list = list.map(|(i, r)| self.rule(r, of(i), functions));
                format!("fields ({})", list.collect::<Vec<_>>().join(", "))
            }
            Rule::Refused(_) => "refused".to_owned(),
        }
    }

    fn place(&self, s: SpanId) -> String {
        self.text.place(self.text.unit.span(s))
    }

    fn target(&self, t: &Target) -> String {
        shown(&self.text.unit.unit, t.of, &t.part)
    }

    fn refusal(&self, r: &Refusal, out: &mut String) {
        let _ = writeln!(
            out,
            "refused ({}) at {}: {}",
            r.reason.word(),
            self.place(r.span),
            r.message
        );
        if !r.drivers.is_empty() {
            let list: Vec<String> = r.drivers.iter().map(|t| self.target(t)).collect();
            let _ = writeln!(out, "    without item: {}", list.join(", "));
        }
    }

    fn item(&self, number: &str, i: &Item, out: &mut String) {
        let word = match &i.kind {
            ItemKind::Assign { .. } => "assign",
            ItemKind::Register { .. } => "register",
            ItemKind::Latch { .. } => "latch",
            ItemKind::Tristate { .. } => "tristate",
        };
        let start = match &i.start {
            Start::Run => "run".to_owned(),
            Start::Wait(on) => {
                let on: Vec<String> = on.iter().map(|e| self.expr(*e)).collect();
                format!("wait on {}", on.join(", "))
            }
        };
        let _ = write!(
            out,
            "    {number}{word} {} : type {}, start {start}",
            self.target(&i.target),
            i.ty.0
        );
        // The primary unit of TIME (LRM 16.3).
        if let Some(Delay { after, mechanism }) = i.delay {
            let _ = match mechanism {
                Mechanism::Transport => write!(out, ", transport after {after} fs"),
                Mechanism::Inertial { reject } => {
                    write!(out, ", reject {reject} fs inertial after {after} fs")
                }
            };
        }
        if i.settled {
            out.push_str(", settled");
        }
        let places: Vec<String> = i.spans.iter().map(|s| self.place(*s)).collect();
        let _ = writeln!(out, ", from {}", places.join(", "));
        let mut line = |name: &str, x: ExprId| {
            let _ = writeln!(out, "      {name}: {}", self.used(x));
        };
        let initial = |i: &Initial| {
            let from = if i.given { "given" } else { "default" };
            format!("      initial: {}, {from}\n", self.value(&i.value, None))
        };
        match &i.kind {
            ItemKind::Assign { data } => line("data", *data),
            ItemKind::Register {
                asynchronous,
                clocks,
                initial: start,
            } => {
                for Arm { condition, value } in asynchronous {
                    line(&format!("async {}", self.used(*condition)), *value);
                }
                for c in clocks {
                    let ty = self.words.exprs[c.edge.clock.index()].ty;
                    let set = |v: &[i64]| {
                        let of = |i: &i64| scalar(self.text.entry(ty), *i);
                        v.iter().map(of).collect::<Vec<_>>().join(" ")
                    };
                    let word = match c.edge.direction {
                        EdgeDirection::Rising => "rising",
                        EdgeDirection::Falling => "falling",
                    };
                    let mark = if c.driven { " driven by an item" } else { "" };
                    let name = format!(
                        "{word} {} from {} to {}{mark}",
                        self.used(c.edge.clock),
                        set(&c.edge.from),
                        set(&c.edge.to)
                    );
                    line(&name, c.data);
                }
                out.push_str(&initial(start));
            }
            ItemKind::Latch {
                enable,
                data,
                initial: start,
            } => {
                line("enable", *enable);
                line("data", *data);
                out.push_str(&initial(start));
            }
            ItemKind::Tristate { enable, data, off } => {
                line("enable", *enable);
                line("data", *data);
                out.push_str(match off {
                    Off::HighImpedance => "      off: 'Z'\n",
                    Off::Null => "      off: null\n",
                });
            }
        }
    }

    fn value(&self, v: &Value, ty: Option<TypeId>) -> String {
        self.text.value(v, ty)
    }

    /// An expression at a place where it is used.
    fn used(&self, id: ExprId) -> String {
        match self.shared[id.index()] {
            true => format!("expr {}", id.0),
            false => self.expr(id),
        }
    }

    /// An expression, with the shared ones below it by their numbers.
    fn expr(&self, id: ExprId) -> String {
        let exprs = &self.words.exprs;
        let mut out = String::new();
        let mut todo = vec![Piece::Expr(id)];
        let mut outermost = true;
        while let Some(piece) = todo.pop() {
            let x = match piece {
                Piece::Text(s) => {
                    out.push_str(&s);
                    continue;
                }
                Piece::Expr(x) => x,
            };
            if !outermost && self.shared[x.index()] {
                let _ = write!(out, "expr {}", x.0);
                continue;
            }
            let e = &exprs[x.index()];
            let of = |e: ExprId| Some(exprs[e.index()].ty);
            let mut parts = match &e.kind {
                ExprKind::Design(k) => self.text.form(k, &Known::Known(e.ty), &of),
                k => self.form(k),
            };
            let joined = matches!(e.kind, ExprKind::Select { .. } | ExprKind::Case { .. });
            if joined && !outermost {
                parts.insert(0, text("("));
                parts.push(text(")"));
            }
            outermost = false;
            todo.extend(parts.into_iter().rev());
        }
        out
    }

    /// The pieces of an expression of a form the design has not.
    fn form(&self, k: &ExprKind) -> Vec<Piece> {
        let mut p = Vec::new();
        match k {
            ExprKind::Design(_) => {}
            ExprKind::State(s) => p.push(Piece::Text(format!("state {}", s.0))),
            ExprKind::Hold => p.push(text("hold")),
            ExprKind::Select { arms, otherwise } => {
                p.push(text("select "));
                for Arm { condition, value } in arms {
                    p.extend([Piece::Expr(*condition), text(": ")]);
                    p.extend([Piece::Expr(*value), text(", ")]);
                }
                p.extend([text("else "), Piece::Expr(*otherwise)]);
            }
            ExprKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                p.push(text(if *matching { "case? " } else { "case " }));
                p.push(Piece::Expr(*selector));
                let ty = self.words.exprs[selector.index()].ty;
                for Alternative { choices, value } in alternatives {
                    p.push(text(", "));
                    p.extend(self.text.choices(choices, Some(ty)));
                    p.extend([text(": "), Piece::Expr(*value)]);
                }
            }
            ExprKind::Update { base, part, value } => {
                p.extend([Piece::Expr(*base), text(" with ")]);
                let mut ty = Some(self.words.exprs[base.index()].ty);
                for s in part {
                    let kind = ty.map(|t| &self.text.entry(t).kind);
                    ty = match (s, kind) {
                        (Step::Index(_), Some(TypeKind::Array { element, .. })) => Some(*element),
                        (Step::Field(f), Some(TypeKind::Record { fields })) => {
                            p.push(Piece::Text(format!(".{}", fields[*f as usize].name)));
                            ty = Some(fields[*f as usize].ty);
                            continue;
                        }
                        _ => ty,
                    };
                    match s {
                        Step::Index(list) => {
                            for (i, x) in list.iter().enumerate() {
                                p.push(text(if i > 0 { ", " } else { "(" }));
                                p.push(Piece::Expr(*x));
                            }
                            p.push(text(")"));
                        }
                        Step::Slice(r) => {
                            p.push(text("("));
                            match r {
                                Bounds::Static(r) => {
                                    p.push(Piece::Text(static_range(r, i64::to_string)));
                                }
                                Bounds::Dynamic(r) => p.extend(dynamic(r)),
                            }
                            p.push(text(")"));
                        }
                        Step::Field(f) => p.push(Piece::Text(format!(".{f}"))),
                    }
                }
                p.extend([text(" => "), Piece::Expr(*value)]);
            }
        }
        p
    }
}
