//! The word stage: its tables hold together, whatever the design is, and an
//! item gives the values of its source (WS-2 to WS-6, WS-12 to WS-15).
//!
//! The values are checked against two statements of the language that do not
//! know of the stage. One is the evaluator of this file, which has the tables
//! of the logic package and of LRM 9.2.3 written out. The other is the
//! evaluation of static expressions: each generated assignment stands once
//! with signals and once for each of several sets of constants, whose items
//! have the values that the tool computed. Generated processes are executed by a
//! model of the sequential statements ([`processes`]), and those with edges by a
//! model of the simulation cycle ([`registers`]).
use downto::SourceId;
use downto::base::strict;
use downto::api::{Severity, ElabRequest, Session, WordLimits, WordReport};
use downto::design::{
    self, BaseType, BinaryOp, Bounds, Callee, Choice, DesignUnit, Direction, DynamicRange, Elements, ExprId,
    IndexRange, Init, Known, ObjectId, ObjectKind, Operation, Range, Segment, Selector, TypeId,
    TypeKind, UnaryOp, Value,
};
use downto::dump;
use downto::word::{Driven, ExprKind, ItemKind, Off, Outcome, Reason, Refused, Step, WordUnit};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

mod common;
#[path = "word/aggregates.rs"]
mod aggregates;
#[path = "word/processes.rs"]
mod processes;
#[path = "word/ranges.rs"]
mod ranges;
#[path = "word/registers.rs"]
mod registers;
#[path = "word/guards.rs"]
mod guards;
#[path = "word/settled.rs"]
mod settled;
#[path = "word/impedance.rs"]
mod impedance;
#[path = "word/instances.rs"]
pub mod instances;
#[path = "word/slices.rs"]
mod slices;
#[path = "word/signals.rs"]
pub mod signals;

use common::mutate::Rng;
use common::pool;
use common::session::Reused;

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn words(text: &str) -> WordReport {
    let s = session(&[("t.vhd", "work", text)]);
    s.word(&ElabRequest::new("work", "top"), WordLimits::default())
        .unwrap()
}

/// How many processes have items, and how many are refused by reason.
pub type Counts<'a> = BTreeMap<&'a str, usize>;

/// The counts of each corpus top that `cargo xtask word` records, of its
/// processes, its refused signals, its anonymous signals and its refused
/// instances, by the design and the number of the top.
pub fn recorded(text: &str) -> HashMap<&str, [Counts<'_>; 4]> {
    fn pairs<'a>(words: impl Iterator<Item = &'a str>) -> Counts<'a> {
        let words: Vec<&str> = words.collect();
        let pairs = words.chunks(2).map(|p| (p[0], p[1].parse().unwrap()));
        pairs.filter(|p| p.1 > 0).collect()
    }
    let rows = text.lines().filter(|l| !l.starts_with(['#', ' ']));
    rows.filter(|l| !l.starts_with("total "))
        .map(|l| {
            let (name, counts) = l.split_once(" lowered ").unwrap();
            let mut rest = counts;
            let mut part = |marker: &str| match rest.split_once(marker) {
                Some((before, counts)) => {
                    rest = before;
                    pairs(counts.split(' '))
                }
                None => Counts::new(),
            };
            let instances = part(" instances ");
            let anonymous = part(" anonymous ");
            let signals = part(" signals ");
            let processes = std::iter::once("items").chain(rest.split(' '));
            (name, [pairs(processes), signals, anonymous, instances])
        })
        .collect()
}

/// Check that the tables of `report` hold together: every process has items
/// or a refusal with its warning, every id is of an entry, an expression
/// stands after those it uses and has a user, and the targets of a process
/// are in order and have no element in common.
pub fn check_report(report: &WordReport) -> Counts<'static> {
    let mut counts = Counts::new();
    assert_eq!(report.design.units.len(), report.units.len());
    let warnings: HashSet<(usize, usize, &str)> = (report.diagnostics.iter())
        .map(|(_, d)| (d.span.range.start, d.span.range.end, d.code))
        .collect();
    if (report.diagnostics.iter()).any(|(_, d)| d.severity == Severity::Error) {
        let mut units = report.units.iter();
        assert!(units.all(|w| w.items.is_empty()), "items of a failed run");
    }
    // What runs in place of a foreign architecture sees all signals.
    if report.design.units.iter().any(|d| is_foreign(&d.unit)) {
        assert!(report.units.iter().all(|w| w.items.is_empty()));
    }
    for (d, w) in report.design.units.iter().zip(&report.units) {
        let u = &d.unit;
        assert_eq!(u.processes.len(), w.processes.len());
        let types = u.types.len() + w.types.len();
        let mut used = vec![false; w.exprs.len()];
        let mut below = Vec::new();
        for (i, e) in w.exprs.iter().enumerate() {
            assert!(e.ty.index() < types, "type {} of expression {i}", e.ty.0);
            below.clear();
            e.kind.operands(&mut below);
            for b in &below {
                assert!(b.index() < i, "expression {i} uses {}", b.0);
                used[b.index()] = true;
            }
            assert!(!matches!(
                e.kind,
                ExprKind::Design(design::ExprKind::Unknown(_))
            ));
        }
        ranges::check(d, w);
        for (i, e) in w.exprs.iter().enumerate() {
            let fixed = is_fixed(u, &e.kind) || matches!(&e.kind,
                ExprKind::Design(design::ExprKind::Convert(x)) if is_fixed(u, &w.exprs[x.index()].kind));
            assert!(fixed || !is_numeric(d, w, e.ty), "expression {i} is numeric: {e:?}");
        }
        // What is unknown can read the activity of the signals around it.
        if has_unknown(u) {
            assert!(w.items.is_empty(), "items next to something unknown in {}", d.name());
        }
        let mut next = 0;
        let mut refused = 0;
        let mut states = 0;
        for (i, p) in w.processes.iter().enumerate() {
            let list = match &p.outcome {
                Outcome::Refused(r) => {
                    assert!(p.early.is_empty(), "a refused process with settled values");
                    assert_eq!(r.index(), refused);
                    refused += 1;
                    let r = &w.refusals[r.index()];
                    assert_eq!(r.of, Refused::Process(design::ProcessId(i as u32)));
                    assert!(!r.message.is_empty());
                    let at = d.span(r.span);
                    let key = (at.start, at.end, r.reason.code());
                    assert!(warnings.contains(&key), "no warning: {}", r.message);
                    if let Some(u) = r.unknown {
                        assert_eq!(r.reason, Reason::Unknown);
                        assert!(u.index() < d.explanations.len());
                    }
                    *counts.entry(r.reason.word()).or_default() += 1;
                    continue;
                }
                Outcome::Items(list) => list,
            };
            *counts.entry("items").or_default() += 1;
            // A value is settled because of some variable, which has a warning.
            let has_settled = list.iter().any(|i| w.items[i.index()].settled);
            assert_eq!(has_settled, !p.early.is_empty());
            for e in &p.early {
                let at = d.span(e.read);
                assert!(warnings.contains(&(at.start, at.end, strict::EARLY_VARIABLE)));
                let kind = &u.objects[e.variable.index()].kind;
                assert!(matches!(kind, ObjectKind::Variable { shared: false }));
            }
            let mut targets = Vec::new();
            for id in list {
                assert_eq!(id.index(), next);
                next += 1;
                let item = &w.items[id.index()];
                assert_eq!(item.process.index(), i);
                assert!(!item.spans.is_empty());
                below.clear();
                item.operands(&mut below);
                below.iter().for_each(|b| used[b.index()] = true);
                let mut values = Vec::new();
                match &item.kind {
                    ItemKind::Assign { data } => values.push(*data),
                    ItemKind::Register { asynchronous, clocks, .. } => {
                        assert!(!clocks.is_empty(), "a register without a clock");
                        values.extend(asynchronous.iter().map(|a| a.value));
                        values.extend(clocks.iter().map(|c| c.data));
                        for c in clocks {
                            let sets = [&c.edge.from, &c.edge.to];
                            assert!(sets.iter().all(|s| !s.is_empty() && s.is_sorted()));
                        }
                    }
                    ItemKind::Latch { data, .. } => values.push(*data),
                    ItemKind::Tristate { data, .. } => values.push(*data),
                }
                // What is stored is read in the values that are stored alone,
                // and a variable reads itself by it.
                let mut todo = match &item.kind {
                    ItemKind::Register { asynchronous, .. } => {
                        asynchronous.iter().map(|a| a.condition).collect()
                    }
                    ItemKind::Latch { enable, .. } => vec![*enable],
                    ItemKind::Tristate { enable, data, .. } => vec![*enable, *data],
                    _ => values.clone(),
                };
                if item.settled {
                    let mut todo = todo.clone();
                    let mut seen = HashSet::new();
                    while let Some(x) = todo.pop() {
                        if seen.insert(x) {
                            let kind = &w.exprs[x.index()].kind;
                            assert!(!matches!(kind, ExprKind::State(_)), "a state in {item:?}");
                            kind.operands(&mut todo);
                        }
                    }
                    let form = &item.kind;
                    assert!(matches!(form, ItemKind::Assign { .. } | ItemKind::Tristate { .. }));
                }
                if let (Driven::State(s), false) = (item.target.of, matches!(item.kind, ItemKind::Assign { .. })) {
                    let mut todo = values.clone();
                    let mut seen = HashSet::new();
                    while let Some(x) = todo.pop() {
                        if seen.insert(x) {
                            let kind = &w.exprs[x.index()].kind;
                            assert!(*kind != ExprKind::State(s), "a state reads itself: {item:?}");
                            kind.operands(&mut todo);
                        }
                    }
                }
                let mut seen = HashSet::new();
                while let Some(x) = todo.pop() {
                    if seen.insert(x) {
                        let kind = &w.exprs[x.index()].kind;
                        assert!(!matches!(kind, ExprKind::Hold), "a hold in {item:?}");
                        kind.operands(&mut todo);
                    }
                }
                let range = |t: TypeId| static_range(d, w, t);
                for v in values {
                    let of = w.exprs[v.index()].ty;
                    assert_eq!(range(item.ty), range(of), "the index values of {item:?}");
                }
                let kind = match item.target.of {
                    Driven::Object(o) => &u.objects[o.index()].kind,
                    Driven::Global(g) => &u.globals[g.index()].kind,
                    Driven::State(s) => {
                        assert_eq!(s.index(), states, "states out of order");
                        states += 1;
                        assert!(targets.iter().all(|t: &(Driven, _)| matches!(t.0, Driven::State(_))));
                        assert!(!matches!(item.kind, ItemKind::Assign { .. }));
                        assert!(item.target.part.is_empty() && item.delay.is_none());
                        let of = &w.states[s.index()];
                        assert_eq!((of.process.index(), of.ty), (i, item.ty));
                        assert!(matches!(
                            u.objects[of.variable.index()].kind,
                            ObjectKind::Variable { shared: false }
                        ));
                        targets.push((item.target.of, Vec::new()));
                        continue;
                    }
                };
                assert!(matches!(
                    kind,
                    ObjectKind::Signal { .. } | ObjectKind::Port { .. }
                ));
                targets.push((item.target.of, item.target.part.clone()));
            }
            assert!(targets.is_sorted_by_key(|t| (!matches!(t.0, Driven::State(_)), t.0)));
            if targets.len() <= 64 {
                for (i, a) in targets.iter().enumerate() {
                    for b in &targets[..i] {
                        assert!(a.0 != b.0 || !overlap(&a.1, &b.1), "{a:?} and {b:?}");
                    }
                }
            }
        }
        assert_eq!(next, w.items.len());
        refused += instances::check(d, w, refused, &warnings, &mut used);
        refused += signals::check(d, w, refused, &warnings);
        refused += instances::refused(w);
        assert_eq!(refused, w.refusals.len());
        assert_eq!(states, w.states.len());
        for e in &w.exprs {
            assert!(!matches!(e.kind, ExprKind::State(s) if s.index() >= states));
        }
        assert!(used.iter().all(|u| *u), "an expression without a user");
        let own = u.types.len();
        let mut named: HashSet<TypeId> = w.exprs.iter().map(|e| e.ty).collect();
        named.extend(w.items.iter().map(|i| i.ty));
        named.extend(w.anonymous.iter().filter_map(|a| a.object.ty.known()));
        for t in &w.types {
            match &t.kind {
                TypeKind::Array { element, .. } => _ = named.insert(*element),
                TypeKind::Record { fields } => named.extend(fields.iter().map(|f| f.ty)),
                _ => {}
            }
        }
        for t in (0..w.types.len()).map(|t| TypeId((own + t) as u32)) {
            assert!(named.contains(&t), "a subtype without a user");
        }
    }
    counts
}

/// Whether an expression, statement, callee or body of the unit is unknown, or
/// what is below it.
fn has_unknown(u: &design::Unit) -> bool {
    let unknown = |c: &design::Call| matches!(c.callee, Callee::Unknown(_));
    let exprs = u.exprs.iter().any(|e| match &e.kind {
        design::ExprKind::Unknown(_) => true,
        design::ExprKind::Call(c) => unknown(c),
        _ => false,
    });
    let stmts = u.stmts.iter().any(|s| match &s.kind {
        design::StmtKind::Unknown(_) => true,
        design::StmtKind::Call(c) => unknown(c),
        _ => false,
    });
    let body = |s: &design::Subprogram| matches!(s.body, design::Body::Unknown(_));
    exprs || stmts || u.subprograms.iter().any(body) || is_incomplete(u)
}

/// Whether a part of the hierarchy below the unit is missing.
fn is_incomplete(u: &design::Unit) -> bool {
    let region = |r: &design::Region| matches!(r.kind, design::RegionKind::Unknown(_));
    let instance = |i: &design::Instance| matches!(i.binding, design::Binding::Unknown(_));
    u.regions.iter().any(region) || u.instances.iter().any(instance)
}

/// Whether the architecture has the attribute FOREIGN of STANDARD.
fn is_foreign(u: &design::Unit) -> bool {
    let of = |a: &&design::Attribute| matches!(a.of, design::Attributed::Architecture);
    let names = u.attributes.iter().filter(of).map(|a| u.expanded_name(a.declaration));
    names.into_iter().any(|n| n == "std.standard.foreign")
}

/// Whether the expression is a value or names a constant.
fn is_fixed(u: &design::Unit, k: &ExprKind) -> bool {
    let kind = match k {
        ExprKind::Design(design::ExprKind::Value(_)) => return true,
        ExprKind::Design(design::ExprKind::Object(o)) => &u.objects[o.index()].kind,
        ExprKind::Design(design::ExprKind::Global(g)) => &u.globals[g.index()].kind,
        _ => return false,
    };
    matches!(kind, ObjectKind::Constant)
}

/// Whether the type is physical or floating-point or has such an element.
fn is_numeric(d: &DesignUnit, w: &WordUnit, t: TypeId) -> bool {
    match &w.ty(d, t).kind {
        TypeKind::Physical { .. } | TypeKind::Floating { .. } => true,
        TypeKind::Array { element, .. } => is_numeric(d, w, *element),
        TypeKind::Record { fields } => fields.iter().any(|f| is_numeric(d, w, f.ty)),
        _ => false,
    }
}

/// The index range of an array type of one dimension.
fn static_range(d: &DesignUnit, w: &WordUnit, t: TypeId) -> Option<Range> {
    match &w.ty(d, t).kind {
        TypeKind::Array { indexes, .. } => match indexes.as_slice() {
            [design::Index {
                range: IndexRange::Static(r),
                ..
            }] => Some(*r),
            _ => None,
        },
        _ => None,
    }
}

/// The index values of a range from left to right.
fn values(r: &Range) -> Vec<i64> {
    match r.direction {
        Direction::To => (r.left..=r.right).collect(),
        Direction::Downto => (r.right..=r.left).rev().collect(),
    }
}

fn overlap(a: &[Selector], b: &[Selector]) -> bool {
    let set = |s: &Selector| match s {
        Selector::Index(v) => vec![v.clone()],
        Selector::Slice(r) => values(r).into_iter().map(|i| vec![i]).collect(),
        Selector::Field(f) => vec![vec![i64::from(*f)]],
    };
    a.iter()
        .zip(b)
        .all(|(a, b)| set(a).iter().any(|i| set(b).contains(i)))
}

// The evaluator.

/// The values of STD_ULOGIC by position.
const LOGIC: &str = "UX01ZWLH-";

/// The tables of the package body of the logic package, a row for each left
/// operand (LRM 16.7).
const AND: [&str; 9] = [
    "UU0UUU0UU",
    "UX0XXX0XX",
    "000000000",
    "UX01XX01X",
    "UX0XXX0XX",
    "UX0XXX0XX",
    "000000000",
    "UX01XX01X",
    "UX0XXX0XX",
];
const OR: [&str; 9] = [
    "UUU1UUU1U",
    "UXX1XXX1X",
    "UX01XX01X",
    "111111111",
    "UXX1XXX1X",
    "UXX1XXX1X",
    "UX01XX01X",
    "111111111",
    "UXX1XXX1X",
];
const XOR: [&str; 9] = [
    "UUUUUUUUU",
    "UXXXXXXXX",
    "UX01XX01X",
    "UX10XX10X",
    "UXXXXXXXX",
    "UXXXXXXXX",
    "UX01XX01X",
    "UX10XX10X",
    "UXXXXXXXX",
];
const NOT: &str = "UX10XX10X";
const X01: &str = "XX01XX01X";
/// The matching equality of two elements (LRM 9.2.3).
const MATCH: [&str; 9] = [
    "UUUUUUUU1",
    "UXXXXXXX1",
    "UX10XX101",
    "UX01XX011",
    "UXXXXXXX1",
    "UXXXXXXX1",
    "UX10XX101",
    "UX01XX011",
    "111111111",
];

fn logic(c: u8) -> i64 {
    LOGIC.bytes().position(|l| l == c).unwrap() as i64
}

fn table(t: &[&str; 9], a: i64, b: i64) -> i64 {
    logic(t[a as usize].as_bytes()[b as usize])
}

fn invert(a: i64) -> i64 {
    logic(NOT.as_bytes()[a as usize])
}

/// A value: a scalar by its position, a composite by its elements from the
/// left.
#[derive(Clone, Debug, PartialEq, Eq)]
enum V {
    Int(i64),
    List(Vec<V>),
}

impl V {
    fn int(&self) -> i64 {
        match self {
            V::Int(i) => *i,
            V::List(_) => panic!("a scalar, not {self:?}"),
        }
    }

    fn list(&self) -> &[V] {
        match self {
            V::List(v) => v,
            V::Int(_) => panic!("a composite, not {self:?}"),
        }
    }

    fn ints(&self) -> Vec<i64> {
        self.list().iter().map(V::int).collect()
    }
}

fn from_ints(v: impl IntoIterator<Item = i64>) -> V {
    V::List(v.into_iter().map(V::Int).collect())
}

fn from_value(v: &Value) -> V {
    match v {
        Value::Integer(i) => V::Int(*i),
        Value::Array(a) => match &a.elements {
            Elements::Positions(v) => from_ints(v.iter().map(|i| i64::from(*i))),
            Elements::Integers(v) => from_ints(v.iter().copied()),
            Elements::Values(v) => V::List(v.iter().map(from_value).collect()),
            Elements::Reals(_) => panic!("reals"),
        },
        Value::Record(v) => V::List(v.iter().map(from_value).collect()),
        Value::Real(_) | Value::Null => panic!("{v:?}"),
    }
}

/// The evaluation of the expressions of one unit for given values of its
/// signals. None is an execution with an error, or one that the standard
/// calls an error for a matching case (LRM 10.9).
struct Eval<'a> {
    d: &'a DesignUnit,
    w: &'a WordUnit,
    signals: &'a HashMap<ObjectId, V>,
    /// The values so far: an expression can have many users.
    known: RefCell<HashMap<ExprId, Option<V>>>,
    /// What the item has stored.
    hold: Option<V>,
    states: &'a [V],
}

impl Eval<'_> {
    fn range(&self, e: ExprId, len: usize) -> Range {
        static_range(self.d, self.w, self.w.exprs[e.index()].ty).unwrap_or(Range {
            left: 0,
            direction: Direction::To,
            right: len as i64 - 1,
        })
    }

    /// Whether an operation is left in `e`.
    fn calls(&self, e: ExprId) -> bool {
        let kind = &self.w.exprs[e.index()].kind;
        let mut below = Vec::new();
        kind.operands(&mut below);
        matches!(kind, ExprKind::Design(design::ExprKind::Call(_)))
            || below.iter().any(|b| self.calls(*b))
    }

    /// Whether the base type of `t` has this name.
    fn is_of(&self, t: TypeId, of: &str) -> bool {
        let last = |d: design::DeclarationId| match self.d.unit.declarations[d.index()].path.last() {
            Some(Segment::Name { name, .. }) => name.as_str() == of,
            _ => false,
        };
        matches!(self.w.ty(self.d, t).base, BaseType::Declared(d) if last(d))
    }

    fn is_logic(&self, t: TypeId) -> bool {
        self.is_of(t, "std_ulogic")
    }

    /// The value of `e`, with as many elements as its subtype has.
    fn expr(&self, e: ExprId) -> Option<V> {
        if let Some(v) = self.known.borrow().get(&e) {
            return v.clone();
        }
        let v = self.computed(e);
        self.known.borrow_mut().insert(e, v.clone());
        v
    }

    fn computed(&self, e: ExprId) -> Option<V> {
        let x = &self.w.exprs[e.index()];
        let v = match &x.kind {
            ExprKind::Design(k) => self.form(e, k)?,
            ExprKind::Select { arms, otherwise } => {
                for a in arms {
                    if self.expr(a.condition)?.int() == 1 {
                        return self.expr(a.value);
                    }
                }
                return self.expr(*otherwise);
            }
            ExprKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                let s = self.expr(*selector)?;
                // For BIT and arrays of it both kinds are the same.
                let ty = self.w.exprs[selector.index()].ty;
                let is_bit = ["bit", "bit_vector"].iter().any(|t| self.is_of(ty, t));
                let matching = *matching && !is_bit;
                let flat = |v: &V| match v {
                    V::Int(i) => vec![*i],
                    V::List(_) => v.ints(),
                };
                if matching && flat(&s).contains(&logic(b'-')) {
                    return None;
                }
                let is = |c: &Choice| match c {
                    Choice::Others => true,
                    Choice::Range(r) => values(r).contains(&s.int()),
                    Choice::Value(v) if matching => {
                        let (v, s) = (flat(&from_value(v)), flat(&s));
                        assert_eq!(v.len(), s.len());
                        let mut pairs = v.iter().zip(s);
                        pairs.all(|(a, b)| table(&MATCH, *a, b) == logic(b'1'))
                    }
                    Choice::Value(v) => from_value(v) == s,
                    c => panic!("{c:?}"),
                };
                let a = alternatives.iter().find(|a| a.choices.iter().any(is));
                return self.expr(a.expect("one alternative is chosen").value);
            }
            ExprKind::Hold => self.hold.clone().expect("a stored value"),
            ExprKind::State(s) => self.states[s.index()].clone(),
            ExprKind::Update { base, part, value } => {
                let v = self.expr(*value)?;
                let whole = self.expr(*base)?;
                self.updated(self.w.exprs[base.index()].ty, None, whole, part, v)?
            }
        };
        if let (V::List(v), Some(r)) = (&v, static_range(self.d, self.w, x.ty)) {
            assert_eq!(v.len(), values(&r).len(), "the length of {x:?}");
        }
        Some(v)
    }

    /// The value `of` of the subtype `t` with `v` where `part` leads to. A
    /// slice of such a value has the index values `slice`.
    fn updated(
        &self,
        t: TypeId,
        slice: Option<Range>,
        of: V,
        part: &[Step],
        v: V,
    ) -> Option<V> {
        let Some((step, rest)) = part.split_first() else {
            return Some(v);
        };
        let V::List(mut list) = of else {
            panic!("a part of {of:?}");
        };
        let range = || slice.unwrap_or_else(|| static_range(self.d, self.w, t).unwrap());
        let place = |i: i64| values(&range()).iter().position(|a| *a == i);
        let (at, t) = match (step, &self.w.ty(self.d, t).kind) {
            (Step::Index(i), TypeKind::Array { element, .. }) => {
                (place(self.expr(i[0])?.int())?, *element)
            }
            (Step::Field(f), TypeKind::Record { fields }) => {
                (*f as usize, fields[*f as usize].ty)
            }
            (Step::Slice(bounds), _) => {
                let r = &self.bounds(bounds)?;
                let at: Option<Vec<usize>> = values(r).into_iter().map(place).collect();
                let at = at?;
                let of = V::List(at.iter().map(|i| list[*i].clone()).collect());
                let v = self.updated(t, Some(*r), of, rest, v)?;
                for (i, v) in at.into_iter().zip(v.list()) {
                    list[i] = v.clone();
                }
                return Some(V::List(list));
            }
            x => panic!("{x:?}"),
        };
        list[at] = self.updated(t, None, list[at].clone(), rest, v)?;
        Some(V::List(list))
    }

    /// The range of a slice.
    fn bounds(&self, of: &Bounds) -> Option<Range> {
        Some(match *of {
            Bounds::Static(r) => r,
            Bounds::Dynamic(DynamicRange::Bounds { left, direction, right }) => Range {
                left: self.expr(left)?.int(),
                direction,
                right: self.expr(right)?.int(),
            },
            Bounds::Dynamic(DynamicRange::Attribute { .. }) => panic!("{of:?}"),
        })
    }

    fn form(&self, e: ExprId, k: &design::ExprKind) -> Option<V> {
        use design::ExprKind as K;
        Some(match k {
            K::Value(v) => from_value(v),
            K::Object(o) => match (self.signals.get(o), &self.d.unit.objects[o.index()].init) {
                (Some(v), _) => v.clone(),
                (None, Some(Init::Value(Known::Known(v)))) => from_value(v),
                (None, i) => panic!("{} has {i:?}", self.d.unit.objects[o.index()].name),
            },
            K::Index { prefix, indexes } => {
                let v = self.expr(*prefix)?;
                let [i] = indexes.as_slice() else {
                    panic!("{indexes:?}");
                };
                let i = self.expr(*i)?.int();
                let at = values(&self.range(*prefix, v.list().len()));
                v.list()[at.iter().position(|a| *a == i)?].clone()
            }
            K::Slice { prefix, range } => {
                let r = &self.bounds(range)?;
                let v = self.expr(*prefix)?;
                let at = values(&self.range(*prefix, v.list().len()));
                let of = |i: i64| Some(v.list()[at.iter().position(|a| *a == i)?].clone());
                V::List(values(r).into_iter().map(of).collect::<Option<_>>()?)
            }
            K::Field { prefix, field } => self.expr(*prefix)?.list()[*field as usize].clone(),
            K::Convert(x) | K::Qualify(x) => self.expr(*x)?,
            K::Aggregate(list) => self.aggregate(e, list)?,
            K::Call(c) => {
                let args: Option<Vec<(V, TypeId)>> = (c.arguments.iter().flatten())
                    .map(|a| Some((self.expr(*a)?, self.w.exprs[a.index()].ty)))
                    .collect();
                self.call(e, &c.callee, &args?)?
            }
            k => panic!("{k:?}"),
        })
    }

    fn aggregate(&self, e: ExprId, list: &[design::Association]) -> Option<V> {
        let t = self.w.ty(self.d, self.w.exprs[e.index()].ty);
        let at = match &t.kind {
            TypeKind::Record { fields } => (0..fields.len() as i64).collect(),
            _ => values(&self.range(e, list.len())),
        };
        let mut out: Vec<Option<V>> = vec![None; at.len()];
        let mut next = 0;
        for a in list {
            let v = self.expr(a.value)?;
            // An element that is a slice of the whole (LRM 9.3.3.3).
            let of = &self.w.ty(self.d, self.w.exprs[a.value.index()].ty).base;
            let parts = match (&v, *of == t.base) {
                (V::List(v), true) => v.clone(),
                _ => vec![v],
            };
            if a.choices.is_empty() {
                for p in parts {
                    out[next] = Some(p);
                    next += 1;
                }
                continue;
            }
            for c in &a.choices {
                let set = match c {
                    Choice::Value(Value::Integer(i)) => vec![*i],
                    Choice::Field(f) => vec![i64::from(*f)],
                    Choice::Range(r) => values(r),
                    Choice::Others => (at.iter().zip(&out))
                        .filter(|(_, v)| v.is_none())
                        .map(|(i, _)| *i)
                        .collect(),
                    c => panic!("{c:?}"),
                };
                let slice = matches!(c, Choice::Range(_)) && *of == t.base;
                assert!(!slice || parts.len() == set.len());
                for (k, i) in set.into_iter().enumerate() {
                    let part = parts[if slice { k } else { 0 }].clone();
                    let place = at.iter().position(|a| *a == i)?;
                    assert_eq!(out[place].replace(part), None, "two choices for {i}");
                }
            }
        }
        Some(V::List(out.into_iter().map(Option::unwrap).collect()))
    }

    fn call(&self, e: ExprId, callee: &Callee, args: &[(V, TypeId)]) -> Option<V> {
        let logical = |o: BinaryOp, a: i64, b: i64, nine: bool| -> i64 {
            use BinaryOp as B;
            let two = |v: bool| i64::from(v);
            match (o, nine) {
                (B::And, true) => table(&AND, a, b),
                (B::Nand, true) => invert(table(&AND, a, b)),
                (B::Or, true) => table(&OR, a, b),
                (B::Nor, true) => invert(table(&OR, a, b)),
                (B::Xor, true) => table(&XOR, a, b),
                (B::Xnor, true) => invert(table(&XOR, a, b)),
                (B::And, false) => two(a == 1 && b == 1),
                (B::Nand, false) => two(!(a == 1 && b == 1)),
                (B::Or, false) => two(a == 1 || b == 1),
                (B::Nor, false) => two(a == 0 && b == 0),
                (B::Xor, false) => two(a != b),
                (B::Xnor, false) => two(a == b),
                _ => panic!("{o:?}"),
            }
        };
        let element = |t: TypeId| match &self.w.ty(self.d, t).kind {
            TypeKind::Array { element, .. } => *element,
            _ => t,
        };
        let joined = |o: BinaryOp, nine: bool| match (&args[0].0, &args[1].0) {
            (V::Int(a), V::Int(b)) => V::Int(logical(o, *a, *b, nine)),
            (V::List(a), V::Int(b)) => from_ints(a.iter().map(|a| logical(o, a.int(), *b, nine))),
            (V::Int(a), V::List(b)) => from_ints(b.iter().map(|b| logical(o, *a, b.int(), nine))),
            (V::List(a), V::List(b)) => {
                assert_eq!(a.len(), b.len());
                from_ints((a.iter().zip(b)).map(|(a, b)| logical(o, a.int(), b.int(), nine)))
            }
        };
        let of_name = |n: &str| {
            Some(match n {
                "and" => BinaryOp::And,
                "nand" => BinaryOp::Nand,
                "or" => BinaryOp::Or,
                "nor" => BinaryOp::Nor,
                "xor" => BinaryOp::Xor,
                "xnor" => BinaryOp::Xnor,
                _ => return None,
            })
        };
        let bool = |b: bool| V::Int(i64::from(b));
        Some(match callee {
            Callee::Operation(Operation::Unary(o)) => {
                let v = &args[0].0;
                match o {
                    UnaryOp::Not => match v {
                        V::Int(i) => V::Int(1 - i),
                        V::List(v) => from_ints(v.iter().map(|i| 1 - i.int())),
                    },
                    UnaryOp::Condition => v.clone(),
                    UnaryOp::Minus => V::Int(-v.int()),
                    o => panic!("{o:?}"),
                }
            }
            Callee::Operation(Operation::Binary(o)) => {
                use BinaryOp as B;
                let (a, b) = (&args[0].0, &args[1].0);
                match o {
                    B::Eq => bool(a == b),
                    B::Ne => bool(a != b),
                    B::Lt | B::Le | B::Gt | B::Ge => {
                        // Arrays by their first difference (LRM 9.2.3).
                        let key = |v: &V| match v {
                            V::Int(i) => vec![*i],
                            V::List(_) => v.ints(),
                        };
                        let order = key(a).cmp(&key(b));
                        bool(match o {
                            B::Lt => order.is_lt(),
                            B::Le => order.is_le(),
                            B::Gt => order.is_gt(),
                            _ => order.is_ge(),
                        })
                    }
                    B::MatchEq | B::MatchNe => {
                        let nine = self.is_logic(element(args[0].1));
                        let (all, one) = if nine { (3, &MATCH) } else { (1, &MATCH) };
                        let equal = |a: i64, b: i64| match nine {
                            true => table(one, a, b),
                            false => i64::from(a == b),
                        };
                        let v = match (a, b) {
                            (V::Int(a), V::Int(b)) => equal(*a, *b),
                            _ => {
                                assert_eq!(a.list().len(), b.list().len());
                                let pairs = a.ints().into_iter().zip(b.ints());
                                pairs.fold(all, |v, (a, b)| {
                                    logical(B::And, v, equal(a, b), nine)
                                })
                            }
                        };
                        V::Int(match (o, nine) {
                            (B::MatchEq, _) => v,
                            (_, true) => invert(v),
                            (_, false) => 1 - v,
                        })
                    }
                    B::Add => V::Int(a.int() + b.int()),
                    B::Sub => V::Int(a.int() - b.int()),
                    B::Mul => V::Int(a.int() * b.int()),
                    B::Mod => V::Int(match b.int() {
                        0 => return None,
                        b => {
                            assert!(b > 0);
                            a.int().rem_euclid(b)
                        }
                    }),
                    B::Concat => {
                        // An operand is of the type of the result or of its
                        // element (LRM 9.2.5).
                        let base = |t: TypeId| &self.w.ty(self.d, t).base;
                        let whole = base(self.w.exprs[e.index()].ty);
                        let mut out = Vec::new();
                        for (v, t) in args {
                            match base(*t) == whole {
                                true => out.extend_from_slice(v.list()),
                                false => out.push(v.clone()),
                            }
                        }
                        V::List(out)
                    }
                    B::Sll | B::Srl | B::Rol | B::Ror => {
                        let v = a.ints();
                        let n = v.len() as i64;
                        let by = match o {
                            B::Sll | B::Rol => b.int(),
                            _ => -b.int(),
                        };
                        let turned = matches!(o, B::Rol | B::Ror);
                        from_ints((0..n).map(|i| match i + by {
                            j if turned => v[j.rem_euclid(n) as usize],
                            j if (0..n).contains(&j) => v[j as usize],
                            _ => 0,
                        }))
                    }
                    o => joined(*o, false),
                }
            }
            Callee::Operation(Operation::Package { declaration, .. }) => {
                let path = &self.d.unit.declarations[declaration.index()].path;
                let name = |i: usize| match &path[i] {
                    Segment::Name { name, .. } => name.as_str().trim_matches('"').to_owned(),
                    s => panic!("{s:?}"),
                };
                let (package, name) = (name(0), name(1));
                match (package.as_str(), name.as_str(), args) {
                    ("std_logic_1164", "??", [(v, _)]) => bool(matches!(v.int(), 3 | 7)),
                    (_, "not", [(V::Int(a), _)]) => V::Int(invert(*a)),
                    (_, "not", [(v, _)]) => from_ints(v.ints().into_iter().map(invert)),
                    ("std_logic_1164", "to_x01", [(v, _)]) => {
                        let one = |a: i64| logic(X01.as_bytes()[a as usize]);
                        match v {
                            V::Int(a) => V::Int(one(*a)),
                            v => from_ints(v.ints().into_iter().map(one)),
                        }
                    }
                    (_, n, [(v, _)]) if of_name(n).is_some() => {
                        // The reduction starts with the neutral value.
                        let (o, not) = match n {
                            "nand" => (BinaryOp::And, true),
                            "nor" => (BinaryOp::Or, true),
                            "xnor" => (BinaryOp::Xor, true),
                            n => (of_name(n)?, false),
                        };
                        let start = if o == BinaryOp::And { 3 } else { 2 };
                        let v = v.ints().into_iter().fold(start, |a, b| logical(o, a, b, true));
                        V::Int(if not { invert(v) } else { v })
                    }
                    (_, n, [_, _]) if of_name(n).is_some() => joined(of_name(n)?, true),
                    ("numeric_std", n, args) => {
                        let signed = args.iter().any(|a| self.is_of(a.1, "unresolved_signed"));
                        arithmetic(n, args, signed)
                    }
                    x => panic!("{x:?}"),
                }
            }
            c => panic!("{c:?}"),
        })
    }
}

/// The functions of the arithmetic package for UNSIGNED and SIGNED (LRM
/// 16.8.5): with a metalogical value, a sum is all `'X'`, a comparison FALSE
/// and a number 0.
fn arithmetic(name: &str, args: &[(V, TypeId)], signed: bool) -> V {
    let number = |v: &V| -> Option<i64> {
        match v {
            V::Int(i) => Some(*i),
            // The first element of a SIGNED counts negative.
            v => (v.ints().into_iter().enumerate()).try_fold(0, |n, (i, b)| match b {
                2 | 6 => Some(2 * n),
                3 | 7 if signed && i == 0 => Some(-1),
                3 | 7 => Some(2 * n + 1),
                _ => None,
            }),
        }
    };
    let len = |v: &V| match v {
        V::Int(_) => 0,
        v => v.list().len(),
    };
    let bits = |n: i64, len: usize| from_ints((0..len).rev().map(|i| 2 + ((n >> i) & 1)));
    let numbers: Vec<Option<i64>> = args.iter().map(|a| number(&a.0)).collect();
    let bool = |b: bool| V::Int(i64::from(b));
    match (name, numbers.as_slice()) {
        ("+" | "-", [a, b]) => {
            let n = len(&args[0].0).max(len(&args[1].0));
            match a.zip(*b) {
                Some((a, b)) if name == "+" => bits(a + b, n),
                Some((a, b)) => bits(a - b, n),
                None => from_ints(vec![1; n]),
            }
        }
        ("=", [a, b]) => bool(a.zip(*b).is_some_and(|(a, b)| a == b)),
        ("<", [a, b]) => bool(a.zip(*b).is_some_and(|(a, b)| a < b)),
        ("to_integer", [a]) => V::Int(a.unwrap_or(0)),
        ("to_unsigned" | "to_signed", [Some(a), Some(n)]) => bits(*a, *n as usize),
        // The sign stays and the elements after it are cut or filled with it.
        ("resize", [_, Some(n)]) if signed => {
            let (v, n) = (args[0].0.ints(), *n as usize);
            let kept = v.len().min(n) - 1;
            let sign = std::iter::repeat_n(v[0], n - kept);
            from_ints(sign.chain(v.iter().copied().skip(v.len() - kept)))
        }
        ("resize", [_, Some(n)]) => {
            let v = args[0].0.ints();
            let zero = std::iter::repeat_n(2, (*n as usize).saturating_sub(v.len()));
            from_ints(zero.chain(v.iter().copied().skip(v.len().saturating_sub(*n as usize))))
        }
        ("shift_left", [_, Some(n)]) => {
            let v = args[0].0.ints();
            let zero = std::iter::repeat_n(2, (*n as usize).min(v.len()));
            from_ints(v.iter().copied().skip(*n as usize).chain(zero))
        }
        x => panic!("{x:?}"),
    }
}

// The generator.

/// The types of the generated expressions; each array has 4 elements, but for
/// [`Ty::Rows`] with 2 of 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ty {
    Logic,
    Vector,
    Unsigned,
    Bit,
    Bits,
    Boolean,
    /// From 0 to 3.
    Integer,
    Signed,
    /// An array of arrays.
    Rows,
    /// An array with negative index values.
    Low,
    /// An enumeration of 4 literals.
    Color,
    /// An array with that enumeration as its index.
    Colors,
}

const COLORS: [&str; 4] = ["red", "green", "blue", "black"];

/// The inputs with their types, as declarations.
const INPUTS: [(&str, Ty, &str); 18] = [
    ("a", Ty::Logic, "std_logic"),
    ("b", Ty::Logic, "std_ulogic"),
    ("c", Ty::Logic, "std_logic"),
    ("v", Ty::Vector, "std_logic_vector(3 downto 0)"),
    ("w", Ty::Vector, "std_logic_vector(0 to 3)"),
    ("u", Ty::Unsigned, "unsigned(3 downto 0)"),
    ("p", Ty::Bit, "bit"),
    ("q", Ty::Bits, "bit_vector(3 downto 0)"),
    ("t", Ty::Boolean, "boolean"),
    ("s", Ty::Boolean, "boolean"),
    ("i", Ty::Integer, "integer range 0 to 3"),
    ("j", Ty::Integer, "natural range 0 to 3"),
    ("nv", Ty::Low, "low(-2 to 1)"),
    ("g", Ty::Signed, "signed(3 downto 0)"),
    ("r", Ty::Rows, "rows"),
    ("h", Ty::Color, "color"),
    ("f", Ty::Color, "color"),
    ("e", Ty::Colors, "by_color"),
];

/// A random value of a type and its literal.
fn literal(ty: Ty, rng: &mut Rng) -> (String, V) {
    // Mostly '0' and '1', so that conditions of both values occur.
    let nine = |rng: &mut Rng| match rng.below(3) {
        0 => rng.below(9) as i64,
        _ => 2 + rng.below(2) as i64,
    };
    let glyph = |i: i64| char::from(LOGIC.as_bytes()[i as usize]);
    match ty {
        Ty::Logic => {
            let i = nine(rng);
            (format!("std_ulogic'('{}')", glyph(i)), V::Int(i))
        }
        Ty::Vector | Ty::Unsigned | Ty::Signed => {
            let v: Vec<i64> = (0..4).map(|_| nine(rng)).collect();
            let text: String = v.iter().map(|i| glyph(*i)).collect();
            let mark = match ty {
                Ty::Vector => "std_logic_vector",
                Ty::Unsigned => "unsigned",
                _ => "signed",
            };
            (format!("{mark}'(\"{text}\")"), from_ints(v))
        }
        Ty::Bit => {
            let i = rng.below(2) as i64;
            (format!("bit'('{i}')"), V::Int(i))
        }
        Ty::Bits => {
            let v: Vec<i64> = (0..4).map(|_| rng.below(2) as i64).collect();
            let text: String = v.iter().map(i64::to_string).collect();
            (format!("bit_vector'(\"{text}\")"), from_ints(v))
        }
        Ty::Boolean => {
            let i = rng.below(2) as i64;
            (["false", "true"][i as usize].into(), V::Int(i))
        }
        Ty::Integer => {
            let i = rng.below(4) as i64;
            (i.to_string(), V::Int(i))
        }
        Ty::Rows => {
            let v: Vec<i64> = (0..4).map(|_| nine(rng)).collect();
            let text: String = v.iter().map(|i| glyph(*i)).collect();
            let row = |v: &[i64]| from_ints(v.iter().copied());
            (
                format!("rows'(\"{}\", \"{}\")", &text[..2], &text[2..]),
                V::List(vec![row(&v[..2]), row(&v[2..])]),
            )
        }
        Ty::Color => {
            let i = rng.below(4);
            (COLORS[i].to_owned(), V::Int(i as i64))
        }
        Ty::Colors | Ty::Low => {
            let v: Vec<i64> = (0..4).map(|_| nine(rng)).collect();
            let text: Vec<String> = v.iter().map(|i| format!("'{}'", glyph(*i))).collect();
            let mark = if ty == Ty::Colors { "by_color" } else { "low4" };
            (format!("{mark}'({})", text.join(", ")), from_ints(v))
        }
    }
}

/// A random expression of a type with at most `depth` operators in each
/// other.
fn expression(ty: Ty, depth: usize, rng: &mut Rng) -> String {
    if depth == 0 || ty == Ty::Color || rng.below(6) == 0 {
        if rng.below(4) == 0 {
            return literal(ty, rng).0;
        }
        let of: Vec<_> = INPUTS.iter().filter(|i| i.1 == ty).collect();
        let k = rng.below(4);
        return match (ty, rng.below(6)) {
            (Ty::Logic, 2) => format!("nv({})", k as i64 - 2),
            (Ty::Logic, 3) => format!("r({})({})", ["-1", "0", "(i mod 2) - 1"][rng.below(3)], k % 2),
            (Ty::Logic, 4) => format!("e({})", ["h", "f", "green", "black"][k]),
            (Ty::Logic, 0) => format!("{}({k})", ["v", "w", "u"][rng.below(3)]),
            (Ty::Logic, 1) => format!("{}({})", ["v", "w"][rng.below(2)], ["i", "j"][rng.below(2)]),
            (Ty::Bit, 0) => format!("q({k})"),
            _ => of[rng.below(of.len())].0.to_owned(),
        };
    }
    let mut e = |ty: Ty| expression(ty, depth - 1, rng);
    let [l, l2] = [e(Ty::Logic), e(Ty::Logic)];
    let same = [e(ty), e(ty)];
    let [x, y] = &same;
    let (vector, bits, number) = (e(Ty::Vector), e(Ty::Bits), e(Ty::Integer));
    let (vector2, number2) = (e(Ty::Vector), e(Ty::Integer));
    let (whole, whole2) = (e(Ty::Unsigned), e(Ty::Unsigned));
    let word = ["and", "or", "xor", "nand", "nor", "xnor"][rng.below(6)];
    let k = rng.below(4);
    match ty {
        Ty::Logic => match rng.below(7) {
            0 => format!("(not {x})"),
            1 => format!("({word} {vector})"),
            2 => format!("({l} ?= {l2})"),
            3 => format!("({vector} ?/= {vector2})"),
            4 => format!("to_x01({x})"),
            _ => format!("({x} {word} {y})"),
        },
        Ty::Vector => match rng.below(12) {
            10 => "four'(r(0) & r(-1))".into(),
            11 => format!("std_logic_vector({})", expression(Ty::Signed, depth - 1, rng)),
            0 => format!("(not {x})"),
            1 => format!("({x} {word} {l})"),
            2 => format!("({l} & v(2 downto 0))"),
            3 => format!("(w(1 to 2) & {l} & {l2})"),
            4 => format!("four'({l}, {l2}, {l}, '1')"),
            5 => format!("four'({k} => {l}, others => {l2})"),
            6 => format!("std_logic_vector({whole})"),
            7 => "four'(v(1 downto 0), w(2 to 3))".into(),
            _ => format!("({x} {word} {y})"),
        },
        Ty::Unsigned => match rng.below(8) {
            0 => format!("({x} - {y})"),
            1 => format!("({x} + {number})"),
            2 => format!("unsigned({vector})"),
            3 => format!("resize(u({k} downto 0), 4)"),
            4 => format!("shift_left({x}, {k})"),
            5 => format!("to_unsigned({number}, 4)"),
            6 => format!("({x} {word} {y})"),
            _ => format!("({x} + {y})"),
        },
        Ty::Signed => match rng.below(8) {
            0 => format!("({x} - {y})"),
            1 => format!("({x} + {number})"),
            2 => format!("signed({vector})"),
            3 => format!("resize(g({k} downto 0), 4)"),
            4 => format!("(resize({x}, 3) & {l})"),
            5 => format!("to_signed({number}, 4)"),
            6 => format!("({x} {word} {y})"),
            _ => format!("({x} + {y})"),
        },
        Ty::Rows => match rng.below(3) {
            0 => "rows'(v(1 downto 0), w(0 to 1))".into(),
            1 => "rows'(0 => r(-1), -1 => r(0))".into(),
            _ => format!("rows'(others => pair_of'({l}, {l2}))"),
        },
        Ty::Low => match rng.below(4) {
            0 => format!("low4'({} => {l}, others => {l2})", k as i64 - 2),
            1 => "low4'(nv(0 to 1), nv(-2 to -1))".into(),
            2 => "low4'(nv(-1 to 1) & nv(-2))".into(),
            _ => format!("low4'({l}, {l2}, {l}, nv(-1))"),
        },
        Ty::Color => unreachable!("it has no operators"),
        Ty::Colors => match rng.below(2) {
            0 => format!("by_color'({} => {l}, others => {l2})", COLORS[k]),
            _ => format!("by_color'({l}, {l2}, e(red), {l})"),
        },
        Ty::Bit => match rng.below(3) {
            0 => format!("(not {x})"),
            1 => format!("({x} ?= {y})"),
            _ => format!("({x} {word} {y})"),
        },
        Ty::Bits => match rng.below(4) {
            0 => format!("(not {x})"),
            1 => format!("({x} {} {number})", ["sll", "srl", "rol", "ror"][rng.below(4)]),
            2 => "(q(1 downto 0) & q(3 downto 2))".into(),
            _ => format!("({x} {word} {y})"),
        },
        Ty::Boolean => match rng.below(14) {
            10 => ["(h = f)", "(h < f)", "(h /= blue)"][rng.below(3)].into(),
            11 | 12 => {
                let [a, b] = [(); 2].map(|()| expression(Ty::Signed, depth - 1, rng));
                format!("({a} {} {b})", ["=", "<"][rng.below(2)])
            }
            13 => format!("(r = {})", expression(Ty::Rows, depth - 1, rng)),
            0 => format!("(not {x})"),
            1 => format!("({l} = '1')"),
            2 => format!("({vector} = {vector2})"),
            3 => format!("({number} < {number2})"),
            4 => format!("({number} /= {number2})"),
            5 => format!("({whole} = {whole2})"),
            6 => format!("({whole} < {whole2})"),
            7 => format!("(?? {l})"),
            8 => format!("({bits} >= q)"),
            _ => format!("({x} {word} {y})"),
        },
        Ty::Integer => match rng.below(5) {
            3 => {
                let whole = expression(Ty::Signed, depth - 1, rng);
                format!("(to_integer({whole}) mod 4)")
            }
            0 => format!("(({x} * {y}) mod 4)"),
            1 => format!("(({x} - {y}) mod 4)"),
            2 => format!("(to_integer({whole}) mod 4)"),
            _ => format!("(({x} + {y}) mod 4)"),
        },
    }
}

/// A concurrent assignment, and the same one to a single signal of the type of
/// the value.
struct Statement {
    declared: String,
    text: String,
    whole_declared: String,
    whole_text: String,
    /// The scalar of the target that each scalar of the value goes to, in the
    /// order of the value: a signal with its index values and elements.
    layout: Vec<String>,
}

/// A random concurrent assignment to the outputs with the number `k`.
fn statement(k: usize, rng: &mut Rng) -> Statement {
    // With the index values of the elements from the left.
    const OUTPUTS: [(Ty, &str, &[&str]); 13] = [
        (Ty::Logic, "std_logic", &[""]),
        (Ty::Vector, "std_logic_vector(3 downto 0)", &["(3)", "(2)", "(1)", "(0)"]),
        (Ty::Vector, "std_logic_vector(0 to 3)", &["(0)", "(1)", "(2)", "(3)"]),
        (Ty::Unsigned, "unsigned(4 downto 1)", &["(4)", "(3)", "(2)", "(1)"]),
        (Ty::Bit, "bit", &[""]),
        (Ty::Bits, "bit_vector(1 to 4)", &["(1)", "(2)", "(3)", "(4)"]),
        (Ty::Boolean, "boolean", &[""]),
        (Ty::Integer, "integer range 0 to 3", &[""]),
        (Ty::Low, "low(1 downto -2)", &["(1)", "(0)", "(-1)", "(-2)"]),
        (Ty::Signed, "signed(1 to 4)", &["(1)", "(2)", "(3)", "(4)"]),
        (Ty::Rows, "rows", &["(-1)(1)", "(-1)(0)", "(0)(1)", "(0)(0)"]),
        (Ty::Color, "color", &[""]),
        (Ty::Colors, "by_color", &["(0)", "(1)", "(2)", "(3)"]),
    ];
    let (ty, mark, parts) = OUTPUTS[rng.below(OUTPUTS.len())];
    let whole_declared = format!("signal y{k} : {mark};");
    let mut declared = whole_declared.clone();
    let mut target = format!("y{k}");
    let mut layout: Vec<String> = parts.iter().map(|p| format!("y{k}{p}")).collect();
    let depth = 1 + rng.below(3);
    let special = match ty {
        Ty::Vector => rng.below(6),
        Ty::Rows => 10 + rng.below(3),
        Ty::Colors => 20 + rng.below(2),
        Ty::Low => 30 + rng.below(2),
        _ => 99,
    };
    let mut split = |d: &str, t: &str, of: [&str; 4]| {
        let named = |s: &str| s.replace('#', &k.to_string());
        (declared, target, layout) = (named(d), named(t), of.map(named).to_vec());
    };
    match special {
        0 => split(
            "signal y#, x# : std_logic; signal z# : pair;",
            "(y#, z#.h, x#)",
            ["y#", "z#.1(0)", "z#.1(1)", "x#"],
        ),
        1 => split(
            "signal y# : std_logic_vector(7 downto 0);",
            "(y#(1), y#(5 downto 4), y#(0))",
            ["y#(1)", "y#(5)", "y#(4)", "y#(0)"],
        ),
        2 => split(
            "signal y# : std_logic_vector(7 downto 0); \
             alias z# : std_logic_vector(0 to 5) is y#(6 downto 1);",
            "z#(1 to 4)",
            ["y#(5)", "y#(4)", "y#(3)", "y#(2)"],
        ),
        10 => split(
            "signal y#, z# : std_logic_vector(0 to 1);",
            "(0 => y#, -1 => z#)",
            ["z#(0)", "z#(1)", "y#(0)", "y#(1)"],
        ),
        11 => split(
            "signal y# : rows; signal z# : std_logic_vector(5 downto 2);",
            "(z#(4 downto 3), y#(-1))",
            ["z#(4)", "z#(3)", "y#(-1)(1)", "y#(-1)(0)"],
        ),
        30 => split(
            "signal y# : low(-3 to 4);",
            "y#(-2 to 1)",
            ["y#(-2)", "y#(-1)", "y#(0)", "y#(1)"],
        ),
        20 => split(
            "signal y#, x# : std_logic; signal z# : pair;",
            "(blue => y#, red => x#, black => z#.h(1), green => z#.h(0))",
            ["x#", "z#.1(0)", "y#", "z#.1(1)"],
        ),
        _ => {}
    }
    let mut e = || expression(ty, depth, rng);
    let [x, y, z] = [e(), e(), e()];
    let [c, d] = [(); 2].map(|()| expression(Ty::Boolean, depth - 1, rng));
    let to = |target: &str, form: usize, other: usize| match form {
        0 | 1 => format!("{target} <= {x};"),
        2 => format!("{target} <= {x} when {c} else {y};"),
        3 => format!("{target} <= {x} when {c} else {y} when {d} else {z} after 1 ns;")
            .replace(" after 1 ns", ""),
        4 => format!("with i select {target} <= {x} when 0 | 3, {y} when 1 to 1, {z} when others;"),
        5 => format!(
            "with h select {target} <= {x} when red | blue, {y} when green to green, \
             {z} when others;"
        ),
        _ => match other {
            0 => format!(
                "with v select? {target} <= {x} when \"1---\", {y} when \"01-0\" | \"0-11\", \
                 {z} when others;"
            ),
            _ => format!(
                "with w select {target} <= {x} when \"1001\", {y} when \"0110\" | \"01X0\", \
                 {z} when others;"
            ),
        },
    };
    let (form, other) = (rng.below(7), rng.below(2));
    Statement {
        text: to(&target, form, other),
        whole_text: to(&format!("y{k}"), form, other),
        declared,
        whole_declared,
        layout,
    }
}

/// The scalars of a value from the left.
fn scalars(v: &V) -> Vec<i64> {
    match v {
        V::Int(i) => vec![*i],
        V::List(v) => v.iter().flat_map(scalars).collect(),
    }
}

impl Eval<'_> {
    /// What an item without a store gives its target, a driver that is `'Z'`
    /// also where it is off. None with an error.
    fn given(&self, item: &downto::word::Item) -> Option<V> {
        match &item.kind {
            ItemKind::Assign { data } => self.expr(*data),
            ItemKind::Tristate { enable, data, off } => {
                assert_eq!(*off, Off::HighImpedance);
                match self.expr(*enable)?.int() {
                    1 => self.expr(*data),
                    _ => {
                        let range = match item.target.part.last() {
                            Some(Selector::Slice(r)) => Some(*r),
                            _ => None,
                        };
                        Some(self.high(item.ty, range))
                    }
                }
            }
            k => panic!("it stores a value: {k:?}"),
        }
    }

    /// The value with `'Z'` in each element.
    fn high(&self, t: TypeId, range: Option<Range>) -> V {
        match &self.w.ty(self.d, t).kind {
            TypeKind::Array { element, .. } => {
                let range = range.or(static_range(self.d, self.w, t)).unwrap();
                V::List(vec![self.high(*element, None); values(&range).len()])
            }
            TypeKind::Record { fields } => V::List(fields.iter().map(|f| self.high(f.ty, None)).collect()),
            _ => V::Int(4),
        }
    }

    /// The scalars of the target of `item`, by name, with those of its value
    /// `v`: the elements match from the left (LRM 9.2.3, 10.5.2.2).
    fn driven(&self, item: &downto::word::Item, v: &V, out: &mut HashMap<String, i64>) {
        let Driven::Object(o) = item.target.of else {
            panic!("{:?}", item.target.of);
        };
        let mut name = self.d.unit.objects[o.index()].name.as_str().to_owned();
        let mut range = None;
        for s in &item.target.part {
            assert!(range.is_none(), "a slice is the last part");
            match s {
                Selector::Index(i) => i.iter().for_each(|i| name += &format!("({i})")),
                Selector::Field(f) => name += &format!(".{f}"),
                Selector::Slice(r) => range = Some(*r),
            }
        }
        self.named(name, item.ty, range, v, out);
    }

    fn named(
        &self,
        name: String,
        t: TypeId,
        range: Option<Range>,
        v: &V,
        out: &mut HashMap<String, i64>,
    ) {
        match (&self.w.ty(self.d, t).kind, v) {
            (TypeKind::Array { element, .. }, V::List(list)) => {
                let range = range.or(static_range(self.d, self.w, t)).unwrap();
                let at = values(&range);
                assert_eq!(at.len(), list.len());
                for (i, v) in at.iter().zip(list) {
                    self.named(format!("{name}({i})"), *element, None, v, out);
                }
            }
            (TypeKind::Record { fields }, V::List(list)) => {
                for (i, (f, v)) in fields.iter().zip(list).enumerate() {
                    self.named(format!("{name}.{i}"), f.ty, None, v, out);
                }
            }
            (_, V::Int(i)) => assert_eq!(out.insert(name, *i), None, "assigned twice"),
            (k, v) => panic!("{k:?} and {v:?}"),
        }
    }
}

/// The start of a generated design, up to its statements.
const HEADER: &str =         "library ieee; use ieee.std_logic_1164.all; use ieee.numeric_std.all;\n\
         entity top is end entity;\narchitecture rtl of top is\n\
         subtype four is std_logic_vector(3 downto 0);\n\
         subtype pair_of is std_logic_vector(1 downto 0);\n\
         type rows is array (integer range -1 to 0) of std_logic_vector(1 downto 0);\n\
         type low is array (integer range <>) of std_logic;\n\
         subtype low4 is low(-2 to 1);\n\
         type color is (red, green, blue, black);\n\
         type by_color is array (color) of std_logic;\n\
         type pair is record f : bit; h : std_logic_vector(0 to 1); end record;\nbegin\n";

const SETS: usize = 6;
const STATEMENTS: usize = 8;

/// A design with the same assignments in a block over signals and, each to one
/// signal, in one block for each of `SETS` sets of constants. The values of
/// these, and the place of each scalar of the values of each assignment.
fn generated(rng: &mut Rng) -> (String, Vec<Vec<V>>, Vec<Vec<String>>) {
    let statements: Vec<Statement> = (0..STATEMENTS).map(|k| statement(k, rng)).collect();
    let mut text = String::from(HEADER);
    let mut sets = Vec::new();
    for n in 0..=SETS {
        let _ = writeln!(text, "b{n} : block");
        let mut set = Vec::new();
        for (name, ty, mark) in INPUTS {
            if n == 0 {
                let _ = writeln!(text, "signal {name} : {mark};");
            } else {
                let (literal, value) = literal(ty, rng);
                let _ = writeln!(text, "constant {name} : {mark} := {literal};");
                set.push(value);
            }
        }
        if n > 0 {
            sets.push(set);
        }
        for s in &statements {
            let d = if n == 0 { &s.declared } else { &s.whole_declared };
            let _ = writeln!(text, "{d}");
        }
        text.push_str("begin\n");
        for s in &statements {
            let s = if n == 0 { &s.text } else { &s.whole_text };
            let _ = writeln!(text, "{s}");
        }
        text.push_str("end block;\n");
    }
    text.push_str("end architecture;\n");
    (text, sets, statements.into_iter().map(|s| s.layout).collect())
}

/// The parameters of a run, for longer ones by hand.
fn number(name: &str, default: u64) -> u64 {
    std::env::var(name).map_or(default, |v| v.parse().unwrap())
}

/// The item of an assignment has, for any values of the signals it reads,
/// the value that the tool computes for the same expression over constants
/// (WS-2, WS-3). `WORD_SEED` and `WORD_DESIGNS` run others.
#[test]
fn items_have_the_values_of_the_source() {
    let designs = number("WORD_DESIGNS", if cfg!(debug_assertions) { 12 } else { 150 });
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0001);
    let inputs: Vec<u64> = (0..designs).collect();
    let results = pool::map(&inputs, |i| format!("design {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let (text, sets, layouts) = generated(&mut rng);
        let s = r.load(&[("t.vhd", "work", &text)]);
        let req = ElabRequest::new("work", "top");
        let report = s.word(&req, WordLimits::default()).unwrap();
        let errors: Vec<_> = (report.diagnostics.iter())
            .filter(|(_, d)| d.severity == downto::base::Severity::Error)
            .map(|(_, d)| format!("{:?}: {}", d.span.range, d.message))
            .collect();
        assert!(errors.is_empty(), "{errors:#?}\n{text}");
        check_report(&report);
        let (d, w) = (&report.design.units[0], &report.units[0]);
        let objects = |region: u32| {
            let list = (0..).map(ObjectId).zip(&d.unit.objects);
            let of: HashMap<&str, ObjectId> = list
                .filter(|(_, o)| o.region.0 == region)
                .map(|(i, o)| (o.name.as_str(), i))
                .collect();
            of
        };
        let block = |n: usize| {
            let processes = d.unit.processes.iter().zip(&w.processes);
            let of: Vec<_> = processes.filter(|(p, _)| p.region.index() == n + 1).collect();
            assert_eq!(of.len(), STATEMENTS);
            of
        };
        let (mut compared, mut folded, mut refused) = (0, 0, 0);
        let names = objects(1);
        for (n, set) in sets.iter().enumerate() {
            let signals: HashMap<ObjectId, V> = INPUTS
                .iter()
                .zip(set)
                .map(|((name, ..), v)| (names[name], v.clone()))
                .collect();
            let of = Eval {
                d,
                w,
                signals: &signals,
                known: RefCell::default(),
                hold: None,
                states: &[],
            };
            for (k, (a, b)) in block(0).iter().zip(block(n + 1)).enumerate() {
                let (Outcome::Items(a), Outcome::Items(b)) = (&a.1.outcome, &b.1.outcome) else {
                    refused += 1;
                    continue;
                };
                let data = |i: &downto::word::ItemId| match &w.items[i.index()].kind {
                    ItemKind::Assign { data } | ItemKind::Tristate { data, .. } => *data,
                    k => unreachable!("nothing stores a value: {k:?}"),
                };
                folded += usize::from(!b.iter().any(|i| of.calls(data(i))));
                compared += 1;
                let mut parts = Some(HashMap::new());
                for item in a.iter().map(|i| &w.items[i.index()]) {
                    match (&mut parts, of.given(item)) {
                        (Some(parts), Some(v)) => of.driven(item, &v, parts),
                        _ => parts = None,
                    }
                }
                // The items of one signal come from the left.
                let whole = b.iter().map(|i| of.given(&w.items[i.index()]));
                let expected = whole.collect::<Option<Vec<V>>>().map(|v| {
                    let v: Vec<i64> = v.iter().flat_map(scalars).collect();
                    assert_eq!(v.len(), layouts[k].len());
                    layouts[k].iter().cloned().zip(v).collect()
                });
                let shown = || format!("set {n}, statement {k}\n{text}\n{}", dump::word(&report));
                assert!(parts == expected, "{parts:?}, not {expected:?}: {}", shown());
            }
        }
        (compared, folded, refused)
    });
    let sum = |f: fn(&(usize, usize, usize)) -> usize| results.iter().map(f).sum::<usize>();
    let (compared, folded, refused) = (sum(|r| r.0), sum(|r| r.1), sum(|r| r.2));
    println!("{compared} values compared, {folded} computed by the tool, {refused} refused");
    assert!(refused * 4 < compared, "{refused} refused, {compared} compared");
    assert!(folded * 10 > compared * 7, "{folded} of {compared} computed by the tool");
}

/// What a statement gives in a unit with the generic `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gives {
    Items(usize),
    Refused(Reason),
}

/// Concurrent statements with what becomes of them. Each stands in a block
/// with the signals of [`LOCALS`].
const SHAPES: &[(&str, Gives)] = {
    use Gives::{Items, Refused};
    use Reason::{
        Activity, Attribute, Clock, Delay, Disconnection, Force, Loop, Postponed, Sensitivity, StateMix, StoredOff, Type,
        Unknown, Unsettled, Wait,
    };
    &[
        ("y <= a and c;", Items(1)),
        ("y <= '1';", Items(1)),
        ("y <= v(i);", Items(1)),
        ("z <= v;", Items(1)),
        ("z <= (others => a);", Items(1)),
        ("z <= (others => 'Z');", Items(1)),
        ("(y, z) <= std_logic_vector'(a & v);", Items(2)),
        ("(o.g, o.f) <= std_logic_vector'(v(1 downto 0) & a) when c = '1' \
             else std_logic_vector'(\"010\");", Items(2)),
        ("o <= (f => a, g => v(1 downto 0));", Items(1)),
        ("y <= a after 1 ns;", Items(1)),
        ("y <= transport a after 1 ns when c else '0' after 1000 ps;", Items(1)),
        ("z(n - 1) <= z(0);", Items(1)),
        ("y <= y and a;", Items(1)),
        ("y <= y after 1 ns;", Items(1)),
        ("with v select y <= a when \"1111\", c when others;", Items(1)),
        ("m(0) <= m(n);", Items(1)),
        ("y <= unaffected;", Items(0)),
        ("y <= a when n > 2 else unaffected;", Items(1)),
        ("y <= a when c = '1';", Items(1)),
        ("y <= a when c = '1' else y;", Items(1)),
        ("(y, z) <= std_logic_vector'(a & z);", Refused(Unknown)),
        ("z(i) <= a;", Refused(Unknown)),
        ("with c select y <= a when '1', y when others;", Items(1)),
        ("y <= y;", Items(1)),
        ("y <= a when c = '1' else 'Z' when a = '0';", Refused(StoredOff)),
        ("y <= a when rising_edge(c) else c;", Refused(Clock)),
        ("y <= '0' when a = '1' else c when rising_edge(c);", Items(1)),
        ("z <= v when rising_edge(c) and n > 2;", Items(1)),
        ("y <= 'Z' when c = '1' else a;", Items(1)),
        ("z <= (0 => 'Z', others => a);", Items(2)),
        ("process (a) begin y <= a; end process;", Items(1)),
        ("assert a = '1' report \"a\";", Items(0)),
        ("postponed assert a = '1' report \"a\";", Refused(Postponed)),
        ("process (all) begin y <= a; z <= v; if c then y <= c; z(0) <= a; end if; end process;",
            Items(3)),
        ("process (all) begin z <= v; z(i) <= a; end process;", Items(1)),
        ("process (all) variable x : std_logic; begin x := a; x := x and c; y <= x; end process;",
            Items(1)),
        ("process (all) variable x : pairs(0 to n); begin x := m; x(i).g(1) := a; m <= x; end process;",
            Items(1)),
        ("process (all) variable x : pairs(0 to n); begin x := (others => (a, \"00\")); \
             x(i).g(1) := c; m <= x; end process;", Items(1)),
        ("process (all) begin if n > 2 then y <= a; end if; end process;", Items(1)),
        ("process (all) begin if c then y <= a; end if; end process;", Items(1)),
        ("process (all) begin if c then z <= v; z(i) <= a; end if; end process;", Items(1)),
        ("process (c) begin if c then y <= a; end if; end process;", Refused(Sensitivity)),
        ("process (all) variable x : std_logic; begin if c then x := a; end if; y <= x; end process;",
            Items(1)),
        ("process (all) variable x : std_logic; begin if c then x := a; end if; y <= x and v(0); \
             end process;", Items(2)),
        ("process (all) variable x : std_logic; begin y <= x; if c then x := a; end if; end process;",
            Refused(Unsettled)),
        ("process (all) variable x : integer := 0; begin if c then x := x + 1; end if; k <= x; \
             end process;", Refused(Unsettled)),
        ("process (all) variable x : real; begin if c then x := 1.0; end if; r <= x; end process;",
            Refused(Type)),
        ("process (c) variable x : std_logic; begin if rising_edge(c) then x := a; end if; y <= x; \
             end process;", Items(1)),
        ("process (all) variable x : std_logic; begin if rising_edge(c) then x := a; end if; \
             y <= x and v(0); end process;", Refused(StateMix)),
        ("process (all) variable x : std_logic; begin if rising_edge(c) then x := v(0); end if; \
             if rising_edge(a) then y <= x; end if; end process;", Refused(Clock)),
        ("process begin wait on c, a until c = '1' and a = '1'; y <= a; end process;", Items(1)),
        ("process (all) begin if rising_edge(c) then y <= a; end if; end process;", Items(1)),
        ("process (c, a) begin if a then y <= '0'; z <= v; elsif c'event and c = '1' then y <= v(i); \
             z <= z(0) & z(n - 1 downto 1); end if; end process;", Refused(Sensitivity)),
        ("process (c, a) begin if rising_edge(c) then y <= v(i); z(i) <= y; end if; \
             if a then y <= '0'; end if; end process;", Items(2)),
        ("process (c) begin if a then y <= '0'; elsif rising_edge(c) then y <= v(0); end if; end process;",
            Refused(Sensitivity)),
        ("process (all) begin if rising_edge(c) then y <= v(0); end if; \
             if rising_edge(a) then y <= v(n - 1); end if; end process;", Items(1)),
        ("process (all) begin if rising_edge(c) then y <= v(0); end if; \
             if rising_edge(a) and i = 0 then y <= v(n - 1); end if; end process;", Refused(Clock)),
        ("process (all) begin if a then y <= '0'; end if; if rising_edge(c) then y <= v(0); end if; \
             end process;", Refused(Clock)),
        ("process (all) begin if c'event then y <= a; end if; end process;", Refused(Clock)),
        ("process (all) begin if rising_edge(c) then y <= 'Z'; end if; end process;", Refused(StoredOff)),
        ("process (all) begin if rising_edge(c) then r <= 1.0; end if; end process;", Refused(Type)),
        ("process (all) begin if rising_edge(c) then watched <= a; end if; end process;", Refused(Activity)),
        ("process (all) variable x : std_logic; begin if rising_edge(c) then y <= x; x := a; end if; \
             end process;", Items(2)),
        ("process begin wait until rising_edge(c); y <= a; z <= v; end process;", Items(2)),
        ("process begin wait on c until c = '1' and a = '1'; m(i).f <= a; end process;", Items(1)),
        ("process begin wait until a = '1' or rising_edge(c); if a = '1' then y <= '0'; else y <= v(i); \
             end if; end process;", Items(1)),
        ("process begin y <= a; wait until rising_edge(c); end process;", Refused(Wait)),
        ("process begin y <= a; wait for 1 ns; end process;", Refused(Wait)),
        ("process begin wait until rising_edge(c); y <= a; wait until rising_edge(c); end process;",
            Refused(Wait)),
        ("process (all) variable x : std_logic; begin y <= x; x := a; end process;", Items(1)),
        ("process (all) begin y <= f(a); end process;", Items(1)),
        ("process (all) begin for j in 0 to 1 loop o.g(j) <= a; end loop; end process;", Items(2)),
        ("process (all) begin y <= '0'; for j in v'range loop next when v(j) = '0'; y <= a; \
             exit when c = '1'; end loop; end process;", Items(1)),
        ("process (all) begin y <= '0'; for j in 0 to i loop y <= a; end loop; end process;",
            Refused(Loop)),
        ("process (all) begin y <= '0'; while c = '1' loop y <= a; end loop; end process;",
            Refused(Loop)),
        ("process (all) begin y <= a; loop null; end loop; end process;", Refused(Loop)),
        ("process (all) begin case c is when '0' | 'L' => y <= a; when others => y <= '0'; end case; \
             end process;", Items(1)),
        ("process (all) begin case i is when 0 to 3 => y <= a; when others => null; end case; \
             end process;", Items(1)),
        ("process (all) begin case v(1 downto 0) is when \"01\" => y <= a; when others => y <= c; \
             end case; end process;", Items(1)),
        ("process (c) begin if rising_edge(c) then case v(1 downto 0) is when \"01\" => y <= a; \
             when others => null; end case; end if; end process;", Items(1)),
        ("with v(1 downto 0) select o.g <= \"00\" when \"01\", o.g when \"10\", unaffected when others;",
            Items(1)),
        ("process begin y <= a; wait on a; end process;", Items(1)),
        ("process (a) begin y <= a and c; end process;", Refused(Sensitivity)),
        ("process (all) begin watched <= a; end process;", Refused(Activity)),
        ("process (all) begin y <= a after 1 ns; y <= c after 1 ns; end process;", Refused(Delay)),
        ("process (all) begin assert now > 1 ns; y <= a; end process;", Refused(Attribute)),
        ("process (all) variable x : real; begin x := r; y <= a when x > 0.5 else c; end process;",
            Refused(Type)),
        ("process (all) begin y <= force a; end process;", Refused(Force)),
        ("y <= guarded a;", Items(1)),
        ("y <= guarded a when v(0) = '1' else v(1);", Items(1)),
        ("y <= a when guard else v(0);", Items(1)),
        ("gb <= guarded a;", Items(1)),
        ("gb <= guarded a after 1 ns;", Refused(Delay)),
        ("gb <= guarded a when v(0) = '1';", Refused(StoredOff)),
        ("gr <= guarded a;", Items(1)),
        ("gr <= guarded a after 1 ns;", Refused(Delay)),
        ("gd <= guarded a;", Refused(Disconnection)),
        ("process (all) begin if guard then gb <= a; else gb <= null; end if; end process;", Items(1)),
        ("process (all) begin if rising_edge(c) then gb <= a; else gb <= null; end if; end process;",
            Refused(StoredOff)),
        ("process (all) begin if rising_edge(c) then gb <= a; gb <= null; end if; end process;",
            Refused(StoredOff)),
        ("process (all) begin if rising_edge(c) then gr <= a; elsif v(0) then gr <= null; end if; end process;",
            Items(1)),
        ("process (all) begin gr <= null; end process;", Items(1)),
        ("y <= f(a);", Items(1)),
        ("y <= a'last_value;", Refused(Attribute)),
        ("y <= a, c after 1 ns;", Refused(Delay)),
        ("y <= a after i * 1 ns;", Refused(Delay)),
        ("y <= a when c = '1' else c after 1 ns;", Refused(Delay)),
        ("postponed y <= a;", Refused(Postponed)),
        ("y <= a'delayed;", Refused(Attribute)),
        ("y <= a when now > 1 ns else c;", Refused(Attribute)),
        ("y <= a when r > 0.5 else c;", Refused(Type)),
        ("r <= 1.0 when c = '1' else 2.0;", Refused(Type)),
        ("r <= 1.0 when n > 0 else 2.0;", Items(1)),
        ("k <= integer(r);", Refused(Type)),
        ("k <= integer(rs(n)) + i;", Refused(Type)),
        ("ks <= integers(rs);", Refused(Type)),
        ("k <= integers(rs)(i);", Refused(Type)),
        ("y <= v(integer(r));", Refused(Type)),
        ("y <= a when integer(r) = i else c;", Refused(Type)),
        ("with integer(rs(0)) select y <= a when 1, c when others;", Refused(Type)),
        ("ks <= (0 => integer(r), others => i);", Refused(Type)),
        ("k <= ks(i);", Items(1)),
        ("y <= m(i).f;", Items(1)),
        ("watched <= a;", Refused(Activity)),
    ]
};

/// The declarations of the block of each statement.
const LOCALS: &str = "signal y, watched : std_logic; signal z : std_logic_vector(n - 1 downto 0); \
     signal o : pair; signal m : pairs(0 to n); signal r : real; \
     type reals is array (natural range <>) of real; signal rs : reals(0 to n); \
     type integers is array (natural range <>) of integer; signal ks : integers(0 to n); \
     signal k : integer; signal gb : std_logic bus; signal gr : std_logic register; \
     signal gd : std_logic bus; disconnect gd : std_logic after 1 ns;";

/// Random concurrent statements in blocks and generate statements, at most
/// `depth` in each other.
fn region(depth: usize, serial: &mut usize, rng: &mut Rng, out: &mut String) {
    for _ in 0..1 + rng.below(3) {
        *serial += 1;
        let k = *serial;
        if depth > 0 && rng.below(3) > 0 {
            let _ = match rng.below(3) {
                0 => writeln!(out, "g{k} : for g in 0 to {} generate", rng.below(3)),
                1 => writeln!(out, "g{k} : if n > {} generate", rng.below(4)),
                _ => writeln!(out, "g{k} : block begin"),
            };
            region(depth - 1, serial, rng, out);
            out.push_str(if out.lines().rev().any(|l| l == format!("g{k} : block begin")) {
                "end block;\n"
            } else {
                "end generate;\n"
            });
            continue;
        }
        let shape = rng.below(SHAPES.len());
        let _ = writeln!(
            out,
            "b{k} : block (c = '1') is {LOCALS} begin\n\
             process (watched'transaction) begin end process;\nx{shape}_{k} : {}\nend block;",
            SHAPES[shape].0
        );
    }
}

/// Files with a tree of units, each instantiated with several generics.
fn hierarchy(rng: &mut Rng) -> Vec<(String, String)> {
    const USE: &str = "library ieee;\nuse ieee.std_logic_1164.all;\nuse work.p.all;\n";
    let mut files = vec![(
        "p.vhd".to_owned(),
        format!(
            "{}package p is\ntype pair is record f : std_logic; g : std_logic_vector(1 downto 0); \
             end record;\ntype pairs is array (natural range <>) of pair;\n\
             function f(x : std_logic) return std_logic;\nend package;\n\
             package body p is\nfunction f(x : std_logic) return std_logic is\n\
             begin return not x; end function;\nend package body;\n",
            USE.replace("use work.p.all;\n", "")
        ),
    )];
    let units = 1 + rng.below(3);
    for u in 0..=units {
        let name = if u == units { "top".to_owned() } else { format!("e{u}") };
        let mut text = format!(
            "{USE}entity {name} is\ngeneric (n : positive := 3);\n\
             port (a, c : in std_logic; v : in std_logic_vector(n - 1 downto 0); \
             i : in integer range 0 to n - 1);\nend entity;\narchitecture rtl of {name} is\nbegin\n"
        );
        region(3, &mut 0, rng, &mut text);
        for below in 0..u {
            for n in 0..1 + rng.below(2) {
                let _ = writeln!(
                    text,
                    "u{below}_{n} : entity work.e{below} generic map ({}) port map (a, c, open, 0);",
                    2 + rng.below(3)
                );
            }
        }
        text = text.replace(", open, 0)", ", (others => a), 0)");
        text.push_str("end architecture;\n");
        files.push((format!("{name}.vhd"), text));
    }
    files
}

fn render(report: &WordReport) -> String {
    let mut out = dump::word(report) + &dump::word_json(report);
    for (path, d) in &report.diagnostics {
        let _ = writeln!(out, "{path}:{:?}: {}: {}", d.span.range, d.code, d.message);
    }
    out
}

/// Each shape gives what [`SHAPES`] says at any depth of blocks, generate
/// statements and instances, whichever order the host adds the files in
/// (WS-12, WS-14). `WORD_SEED` and `WORD_HIERARCHIES` run others.
#[test]
fn shapes_have_items_or_their_reason_in_every_place() {
    let trees = number("WORD_HIERARCHIES", if cfg!(debug_assertions) { 60 } else { 120 });
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0002);
    let inputs: Vec<u64> = (0..trees).collect();
    let results = pool::map(&inputs, |i| format!("tree {i}"), Reused::new, |r, k| {
        let mut rng = Rng(seed.wrapping_add(k.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let files = hierarchy(&mut rng);
        let mut order: Vec<(&str, &str, &str)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), "work", t.as_str()))
            .collect();
        let req = ElabRequest::new("work", "top");
        let limits = WordLimits::default();
        let report = r.load(&order).word(&req, limits).unwrap();
        for (p, d) in &report.diagnostics {
            assert!(
                d.severity != downto::base::Severity::Error,
                "{p}: {}: {}\n{files:#?}",
                d.code,
                d.message
            );
        }
        check_report(&report);
        order.reverse();
        let other = r.load(&order).word(&req, limits).unwrap();
        assert_eq!(render(&report), render(&other), "{files:#?}");
        let mut seen = vec![0usize; SHAPES.len()];
        for (d, w) in report.design.units.iter().zip(&report.units) {
            for (p, o) in d.unit.processes.iter().zip(&w.processes) {
                let label = p.label.as_ref().map_or("", |l| l.as_str());
                let Some(shape) = label.strip_prefix('x').and_then(|l| l.split('_').next()) else {
                    continue;
                };
                let shape: usize = shape.parse().unwrap();
                seen[shape] += 1;
                let gives = match &o.outcome {
                    Outcome::Items(v) => Gives::Items(v.len()),
                    Outcome::Refused(r) => Gives::Refused(w.refusals[r.index()].reason),
                };
                let expected = SHAPES[shape].1;
                assert_eq!(gives, expected, "{label} {}: {}", SHAPES[shape].0, d.name());
            }
        }
        seen
    });
    let mut seen = vec![0; SHAPES.len()];
    for r in &results {
        seen.iter_mut().zip(r).for_each(|(a, b)| *a += b);
    }
    println!("{} statements in {trees} trees", seen.iter().sum::<usize>());
    let missing: Vec<&str> = SHAPES
        .iter()
        .zip(&seen)
        .filter(|(_, n)| **n == 0)
        .map(|(s, _)| s.0)
        .collect();
    assert!(missing.is_empty(), "shapes in no tree: {missing:?}");
}

/// Fixtures of this stage with random faults give words whose tables hold
/// together. `WORD_SEED` and `WORD_MUTATIONS`, a number for each fixture,
/// run others.
#[test]
fn mutated_fixtures_have_words() {
    let mut paths = Vec::new();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit/word");
    common::edits::lit_fixtures(&dir, &mut paths);
    paths.sort();
    let inputs: Vec<String> = paths
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let per_input = number("WORD_MUTATIONS", if cfg!(debug_assertions) { 4 } else { 40 });
    let failures = std::sync::Mutex::new(Vec::new());
    for mutate in [common::mutate::mutations, common::mutate::renamings] {
        common::mutate::each_mutation_by(
            mutate,
            &inputs,
            number("WORD_SEED", 0x5EED_0000_1076_0003),
            per_input as usize,
            Session::default,
            |s, text| {
                s.set_file(SourceId(0), "m.vhd", "work", text);
                let mut req = ElabRequest::new("work", "top");
                req.max_instances = 4096;
                req.max_depth = 12;
                let Ok(report) = s.word(&req, WordLimits { max_steps: 64 }) else {
                    return;
                };
                let check = || {
                    check_report(&report);
                    render(&report)
                };
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(check)).is_err() {
                    failures.lock().unwrap().push(text.to_owned());
                }
            },
        );
    }
    let failures = failures.into_inner().unwrap();
    assert!(failures.is_empty(), "{} faults, one of them:\n{}", failures.len(), failures[0]);
}

/// Words name their places by index, so an edit that only moves text leaves
/// those of a unit equal (WS-14).
#[test]
fn moving_text_keeps_the_words() {
    let text = "entity top is port (a, b : in bit; x, y : out bit); end entity;\n\
                architecture rtl of top is begin\nx <= a and b;\ny <= a when b = '1';\n\
                end architecture;\n";
    let (before, after) = (words(text), words(&format!("-- A new first line.\n{text}")));
    assert_eq!(before.units, after.units);
    assert_ne!(render(&before), render(&after));
    assert_ne!(before.units, words(&text.replace("and", "or")).units);
}

/// A process statement has the steps of WS-15: one for each statement, one for
/// each value that an if statement joins, and those of the parts an assignment
/// or a read has beyond the first.
#[test]
fn a_process_statement_has_a_budget_of_steps() {
    let steps = |body: &str| {
        let text = format!(
            "entity top is port (a, b, c : in bit; v : in bit_vector(0 to 3)); end entity;\n\
             architecture rtl of top is signal x, y : bit; signal w, z : bit_vector(0 to 3);\n\
             function f(p : bit) return bit is begin return p; end function;\n\
             procedure g(p : bit; variable q : out bit_vector) is variable r : bit; begin\n\
             r := p; q := (r, r, r, r); end procedure; begin\n\
             process (all) variable n : bit_vector(0 to 3); begin {body} end process;\n\
             end architecture;\n"
        );
        let s = session(&[("t.vhd", "work", &text)]);
        let fits = |max_steps| {
            let req = ElabRequest::new("work", "top");
            let report = s.word(&req, WordLimits { max_steps }).unwrap();
            let counts = check_report(&report);
            let is_over = counts == Counts::from([("limit", 1)]);
            assert!(is_over || counts == Counts::from([("items", 1)]), "{counts:?}");
            !is_over
        };
        (0..100).find(|n| fits(*n)).unwrap()
    };
    assert_eq!(steps(""), 0);
    assert_eq!(steps("null; assert a = '1';"), 2);
    assert_eq!(steps("x <= a; x <= b;"), 2);
    // Three statements, and two values of one part.
    assert_eq!(steps("x <= a; if c then x <= b; end if;"), 5);
    // Three values of two parts.
    assert_eq!(steps("if c then x <= a; y <= b; elsif b then x <= b; y <= a; else x <= c; y <= c; \
                      end if;"), 7 + 6);
    // The whole has two parts, and is read with both.
    assert_eq!(steps("n := v; n(0) := a; w <= n;"), 3 + 1 + 1);
    // The runs, the values that are compared, and each edge with each run and
    // with each other one: a run with an edge takes one step for the part too.
    assert_eq!(steps("if rising_edge(c) then x <= a; end if;"), (1 + 3) + 5 + (2 + 1));
    assert_eq!(
        steps("if rising_edge(c) then x <= a; elsif falling_edge(c) then x <= b; end if;"),
        (1 + 3 + 3) + 7 + (6 + 4)
    );
    // The statement, the start of each iteration and the end, and what is
    // executed in them.
    assert_eq!(steps("for k in 0 to 2 loop x <= v(k); end loop;"), 1 + 4 + 3);
    let nested = "for k in 0 to 2 loop for j in 0 to 1 loop x <= a; end loop; end loop;";
    assert_eq!(steps(nested), 1 + 4 + 3 * (1 + 3 + 2));
    // Each jump that may be taken takes two more for what it joins.
    for jump in ["next", "exit"] {
        let body = format!("x <= a; for k in 0 to 2 loop {jump} when v(k); x <= v(k); end loop;");
        assert_eq!(steps(&body), 1 + (1 + 4 + 2 * 3) + 6);
    }
    // The choices too, and two values of one part.
    assert_eq!(
        steps("x <= a; case v is when \"0101\" | \"0111\" => x <= b; when others => null; end case;"),
        1 + (1 + 3) + 2 + 2
    );
    // The statement; the call, its parameter and its result; the statement in
    // it; and the result put back.
    assert_eq!(steps("x <= f(a);"), 1 + 3 + 1 + 1);
    assert_eq!(steps("x <= f(f(a));"), 1 + 2 * (3 + 1 + 1));
    // Two parameters, a local object and one part of each.
    assert_eq!(steps("g(a, n); x <= n(0);"), 1 + (1 + 2 + 1 + 2) + 2 + 2 + 1);
}

/// A process with more edges than a set of them can have is refused, and so is
/// one with too many sets that can occur in one cycle (WS-7, WS-15).
#[test]
fn edges_have_a_limit() {
    let run = |clocks: usize| {
        let mut body = String::new();
        for k in 0..clocks {
            let _ = writeln!(body, "if rising_edge(c({k})) then x({k}) <= a; end if;");
        }
        let text = format!(
            "entity top is port (a : in bit; c : in bit_vector(0 to {clocks})); end entity;\n\
             architecture rtl of top is signal x : bit_vector(0 to {clocks}); begin\n\
             process (all) begin\n{body}end process;\nend architecture;\n"
        );
        let report = words(&text);
        let counts = check_report(&report);
        (counts, report.units[0].refusals.first().map(|r| r.message.clone()))
    };
    let limit = |message: &str| (Counts::from([("limit", 1)]), Some(message.to_owned()));
    assert_eq!(run(6), (Counts::from([("items", 1)]), None));
    assert_eq!(run(64), limit("the process takes more than 1048576 steps to execute"));
    assert_eq!(run(65), limit("the process has more than 64 edges"));
}

/// A process has the steps of its assignments and joined values (WS-15): 3
/// assignments of 2 parts are 9 steps, where one alone is 1.
#[test]
fn a_process_has_a_budget_of_steps() {
    let text = "entity top is port (a, b, c : in bit); end entity;\n\
                architecture rtl of top is signal x, y, z : bit; signal v : bit_vector(0 to 1); begin\n\
                (x, y) <= v when a = '1' else v(1) & v(0) when b = '1' else bit_vector'(\"01\");\n\
                z <= c;\nend architecture;\n";
    let s = session(&[("t.vhd", "work", text)]);
    let run = |max_steps| {
        let req = ElabRequest::new("work", "top");
        let report = s.word(&req, WordLimits { max_steps }).unwrap();
        check_report(&report)
    };
    assert_eq!(run(9), Counts::from([("items", 2)]));
    assert_eq!(run(8), Counts::from([("items", 1), ("limit", 1)]));
    assert_eq!(run(1), Counts::from([("items", 1), ("limit", 1)]));
    assert_eq!(run(0), Counts::from([("limit", 2)]));
}

/// A part of the hierarchy that is missing, in whatever way, observes what
/// anything in the sources could observe there: the signals of packages, those
/// of its unit with their nets, and all where a source has an external name or
/// any library an architecture with the attribute FOREIGN of STANDARD (WS-2).
#[test]
fn a_missing_part_of_the_hierarchy_observes_what_it_can_hold() {
    let instance = "m : entity work.model port map (p, o);";
    // How it can be missing: the statement of `mid`, the limits on depth and
    // on instances, and whether it is there after all.
    let ways = [
        (format!("g : if given = 1 generate {instance} end generate;"), 128, 100, false),
        (
            format!(
                "g : if false generate elsif given = 1 generate {instance} \
                 else generate end generate;"
            ),
            128,
            100,
            false,
        ),
        (format!("g : for i in 1 to given generate {instance} end generate;"), 128, 100, false),
        (
            format!(
                "g : case given generate when 1 => {instance} when others => end generate;"
            ),
            128,
            100,
            false,
        ),
        (
            format!(
                "b : block begin g : if true generate h : if given = 1 generate {instance} \
                 end generate; end generate; end block;"
            ),
            128,
            100,
            false,
        ),
        ("m : entity work.ranged generic map (0) port map (p, o);".to_owned(), 128, 100, false),
        ("m : entity work.ranged generic map (given) port map (p, o);".to_owned(), 128, 100, false),
        ("m : entity work.absent port map (p, o);".to_owned(), 128, 100, false),
        ("m : entity work.model(absent) port map (p, o);".to_owned(), 128, 100, false),
        ("m : configuration work.absent port map (p, o);".to_owned(), 128, 100, false),
        ("m : component absent port map (p, o);".to_owned(), 128, 100, false),
        (instance.to_owned(), 1, 100, false),
        (instance.to_owned(), 128, 2, false),
        (format!("b : block begin {instance} end block;"), 128, 2, false),
        (format!("g : if true generate {instance} end generate;"), 128, 2, false),
        (format!("g : for i in 1 to 9 generate {instance} end generate;"), 128, 4, false),
        (format!("g : for i in 1 to 9 generate {instance} end generate;"), 128, 8, false),
        // Not missing: elaborated, not generated, and bound to nothing.
        (instance.to_owned(), 128, 100, true),
        (format!("g : if false generate {instance} end generate;"), 128, 100, true),
        ("m : component cell port map (p, o);".to_owned(), 128, 100, true),
    ];
    let foreign = "entity other is end;\narchitecture c of other is\n\
                   attribute foreign of c : architecture is \"lib m\";\nbegin end;\n";
    // What a source can have, and whether each part of the design is seen then.
    let contents = [
        ("", false),
        (foreign, true),
        (
            "entity other is end;\narchitecture c of other is\nattribute foreign : string;\n\
             attribute foreign of c : architecture is \"lib m\";\nbegin end;\n",
            false,
        ),
        (
            "entity other is end;\narchitecture c of other is\n\
             attribute foreign of all : architecture is \"lib m\";\nbegin end;\n",
            false,
        ),
        (
            "package other is\nalias far is << signal .top.apart : bit >>;\nend;\n",
            true,
        ),
    ];
    for (statement, max_depth, max_instances, complete) in &ways {
        for (content, all) in contents {
            for library in ["work", "elsewhere"] {
                let text = format!(
                    "package p is\nsignal common : bit;\nfunction given return integer;\n\
                     attribute foreign of given : function is \"lib given\";\nend;\n\
                     entity model is port (p : in bit; o : out bit); end;\n\
                     architecture rtl of model is begin end;\n\
                     entity ranged is generic (k : positive); port (p : in bit; o : out bit); end;\n\
                     architecture rtl of ranged is begin\n\
                     g : if k = 3 generate {instance} end generate;\nend;\n\
                     use work.p.all;\n\
                     entity mid is port (p : in bit; o : out bit); end;\n\
                     architecture rtl of mid is\n\
                     component cell is port (p : in bit; o : out bit); end component;\n\
                     begin\n{statement}\nend;\n\
                     entity top is port (a : in bit); end;\n\
                     architecture rtl of top is signal apart, near, out_of : bit; begin\n\
                     apart <= a;\nwork.p.common <= a;\nnear <= a;\n\
                     m : entity work.mid port map (near, out_of);\nend;\n"
                );
                let s = session(&[("t.vhd", "work", &text), ("u.vhd", library, content)]);
                let mut req = ElabRequest::new("work", "top");
                (req.max_depth, req.max_instances) = (*max_depth, *max_instances);
                let report = s.word(&req, WordLimits::default()).unwrap();
                check_report(&report);
                let units = report.design.units.iter();
                let missing = units.filter(|d| is_incomplete(&d.unit)).count();
                assert_eq!(missing == 0, *complete, "{statement}");
                let top = report.units.last().unwrap();
                let items = top.items.len();
                let mut diagnostics = report.diagnostics.iter();
                let failed = diagnostics.any(|(_, d)| d.severity == Severity::Error);
                let expected = match (complete, all) {
                    _ if failed => 0,
                    (true, _) => 3,
                    (false, true) => 0,
                    (false, false) => 1,
                };
                assert_eq!(items, expected, "{statement}\nwith {library}:\n{content}");
            }
        }
    }
}

/// What a design that is complete can hold that turns the activity of `s`, or
/// that of every signal, into a value: a conversion function that is evaluated
/// again with the net (LRM 14.7.3.3, 14.7.3.4). A procedure or impure function
/// outside VHDL does it where a source has one, called or not (LRM 4.2.1,
/// 21.3.2.5).
#[test]
fn what_runs_with_a_net_or_outside_vhdl_observes() {
    let probe = "impure function probe return integer;\n\
                 attribute foreign of probe : function is \"lib probe\";\n";
    let look = "procedure look;\nattribute foreign of look : procedure is \"lib look\";\n";
    let left_out = |designators: &str| {
        format!(
            "constant k : bit := '0';\nconstant v : bit_vector(0 to 1) := \"00\";\n\
             procedure look(x : bit) is begin end;\n\
             impure function odd_one return bit is begin return '0'; end;\n\
             function even_one return bit is begin return '0'; end;\n\
             attribute foreign of {designators} is \"lib some\";\n"
        )
    };
    let by_subtype = left_out("look [k'subtype] : procedure");
    let by_element = left_out("look [v'element] : procedure");
    let by_result = left_out("odd_one [return k'subtype] : function");
    let one_of_two = left_out("even_one, odd_one [return k'subtype] : function");
    let watch = "function watch(signal x : in bit) return integer;\n\
                 attribute foreign of watch : function is \"lib watch\";\n";
    let probe_body = &format!("{probe}impure function probe return integer is begin return 0; end;\n");
    let look_body = &format!("{look}procedure look is begin end;\n");
    let steady = "function steady(x : bit) return bit;\n\
                  attribute foreign of steady : function is \"lib steady\";\n";
    let odd = "impure function odd(x : bit) return bit is begin return x xor b; end;\n\
               impure function again(x : bit) return bit is begin return odd(x); end;\n\
               function pure_one(x : bit) return bit is begin return not x; end;\n\
               component cell is port (p : in bit); end component;\n";
    let wrap = "impure function wrap return integer;\n";
    let wrapped = "impure function probe return integer is begin return 0; end;\n\
                   impure function wrap return integer is begin return probe; end;\n";
    let steady_body = "function steady(x : bit) return bit is begin return x; end;\n\
                       constant c : bit := steady('1');\n";
    let grid = "type grid is array (0 to 1, 0 to 1) of bit;\nsignal m : grid;\n";
    let unknown = "m <= ((a, b), (b, a));\n";
    // The declarations of a package, of its body, and of `top`, the statements
    // of `top`, and which of `s` and `t` are observed.
    let cases = [
        ("", "", odd, "u : entity work.sub port map (p => odd(s), q => open);", "s"),
        ("", "", odd, "u : entity work.sub port map (p => again(s), q => open);", "s"),
        ("", "", odd, "u : entity work.sub port map (p => pure_one(s), q => open);", ""),
        ("", "", odd, "k : block port (p : in bit); port map (p => odd(s)); begin end block;", "s"),
        ("", "", odd, "k : block port (p : in bit); port map (p => pure_one(s)); begin end block;", ""),
        ("", "", odd, "u : entity work.outer port map (p => odd(s));", "s"),
        ("", "", odd, "u : entity work.sub port map (p => a, odd(q) => z);", "?"),
        ("", "", odd, "k : block port (p : in bit; q : out bit); port map (p => s, odd(q) => z); begin end block;", "?"),
        ("", "", odd, "u : component cell port map (p => odd(s));", "s"),
        (steady, "", "", "u : entity work.sub port map (p => work.p.steady(s), q => open);", ""),
        (steady, "", grid, unknown, "?"),
        // A procedure or impure function outside VHDL, whatever the design does
        // with it: nothing, call it, or call it while something is elaborated.
        (probe, "", "", "", "st"),
        (look, "", "", "", "st"),
        ("", probe_body, "", "", "st"),
        ("", "", probe_body, "", "st"),
        ("", "", look_body, "", "st"),
        ("", "", "", &format!("process (b) {probe_body}begin end process;"), "st"),
        ("", "", &format!("procedure outer is {look_body}begin end;\n"), "", "st"),
        (probe, "", grid, unknown, "st"),
        (probe, "", "", "process (b) begin z <= bit'val(work.p.probe); end process;", "st"),
        (look, "", "", "process (b) begin work.p.look; end process;", "st"),
        (look, "", "", "work.p.look;", "st"),
        (probe, "", "impure function wrap return integer is begin return work.p.probe; end;\n", "process (b) begin z <= bit'val(wrap); end process;", "st"),
        (probe, "", "alias q is work.p.probe [return integer];\n", "process (b) begin z <= bit'val(q); end process;", "st"),
        (probe, "", "constant c : integer := work.p.probe;\n", "", "st"),
        (probe, "", "type wide is array (0 to work.p.probe) of bit;\n", "", "st"),
        (probe, "", "", "process (b) variable x : bit_vector(0 to work.p.probe); begin end process;", "st"),
        (probe, "", "", "process (b) variable x : integer range 0 to work.p.probe; begin end process;", "st"),
        (probe, "", "", "process (b) subtype part is integer range 0 to work.p.probe; begin end process;", "st"),
        (probe, "", "", "process (b) package i is new work.sized generic map (work.p.probe); begin end process;", "st"),
        (probe, "", "", "process (b) attribute size : integer; variable x : bit; attribute size of x : variable is work.p.probe; begin end process;", "st"),
        (probe, "", "", "process (b) impure function wrap return integer is begin return work.p.probe; end; variable x : bit_vector(0 to wrap); begin end process;", "st"),
        (probe, "", "", "k : block generic (n : integer); generic map (n => work.p.probe); begin end block;", "st"),
        (probe, "", "", "u : entity work.counted generic map (work.p.probe);", "st"),
        // One that has a body in VHDL too.
        (&format!("{probe}{wrap}"), wrapped, "", "", "st"),
        // Named by the other forms of an attribute specification.
        ("procedure look;\nattribute foreign of all : procedure is \"lib look\";\n", "", "", "", "st"),
        ("procedure look;\nattribute foreign of others : procedure is \"lib look\";\n", "", "", "", "st"),
        ("procedure look;\nprocedure look(x : bit);\nattribute foreign of look [bit] : procedure is \"lib look\";\n", "", "", "", "st"),
        ("procedure look;\nalias peek is look [];\nattribute foreign of peek : procedure is \"lib look\";\n", "", "", "", "st"),
        ("impure function \"+\"(x : bit) return bit;\nattribute foreign of \"+\" : function is \"lib plus\";\n", "", "", "", "st"),
        // An attribute of the user, and the subprograms of the bundled packages.
        ("procedure look;\nattribute foreign : string;\nattribute foreign of look : procedure is \"lib look\";\n", "procedure look is begin end;\n", "", "", ""),
        ("", "", "constant c : time := now;\n", "process (b) use std.textio.all; use std.env.all; variable l : line; variable r : time := resolution_limit; begin write(l, now); writeline(output, l); stop; end process;", ""),
        // One that typing leaves out, as it does not know a type of the signature.
        ("", "", &by_subtype, "look(a);", "st"),
        ("", &by_subtype, "", "", "st"),
        ("", "", &by_element, "", "st"),
        ("", &by_element, "", "", "st"),
        ("", "", &by_result, "", "st"),
        ("", &by_result, "", "", "st"),
        ("", "", &one_of_two, "", "st"),
        ("", &one_of_two, "", "", "st"),
        // An alias of a pure function stands for it.
        ("function f return bit;\nalias q is f [return bit];\nattribute foreign of q : function is \"lib f\";\n", "", "", "", ""),
        // A pure function that takes a signal can do so with that one.
        (watch, "", "", "process (b) variable v : bit_vector(0 to work.p.watch(s)); begin end process;", "st"),
        (watch, "", "", "process (b) variable v : integer := work.p.watch(s); begin end process;", "st"),
        (watch, "", "", "process (b) subtype part is integer range 0 to work.p.watch(s); begin end process;", "st"),
        (watch, "", "", "process (b) package i is new work.sized generic map (work.p.watch(s)); begin end process;", "st"),
        (watch, "", "", "process (b) variable v : integer; begin v := work.p.watch(s); end process;", "st"),
        (watch, "", "", "k : block generic (n : integer); generic map (n => work.p.watch(s)); begin end block;", "st"),
        (watch, "", "", "", "st"),
        // Any other pure function has its result only.
        (steady, steady_body, "", "", ""),
    ];
    for (package, package_body, declarations, statements, observed) in &cases {
        let body = match package_body.is_empty() {
            true => String::new(),
            false => format!("package body p is\n{package_body}end;\n"),
        };
        let package = format!("package p is\n{package}end;\n{body}");
        let text = format!(
            "package sized is generic (n : integer); end;\n\
             entity counted is generic (n : integer); end;\n\
             architecture rtl of counted is begin end;\n\
             entity sub is port (p : in bit; q : out bit); end;\n\
             architecture rtl of sub is begin end;\n\
             entity outer is port (p : in bit); end;\n\
             architecture rtl of outer is begin\n\
             i : entity work.sub port map (p => p, q => open);\nend;\n\
             entity top is port (a, b : in bit; z : out bit); end;\n\
             architecture rtl of top is\nsignal s, t : bit;\n{declarations}begin\n\
             s <= a;\nt <= a;\n{statements}\nend;\n"
        );
        // A package that `top` does not name can be of any library.
        let named = format!("{declarations}{statements}").contains("work.p");
        for library in ["work", "elsewhere"] {
            if named && library != "work" {
                continue;
            }
            let s = session(&[("t.vhd", "work", &text), ("p.vhd", library, &package)]);
            let req = ElabRequest::new("work", "top");
            let report = s.word(&req, WordLimits::default()).unwrap();
            let errors: Vec<_> = (report.diagnostics.iter())
                .filter(|(_, d)| d.severity == Severity::Error)
                .collect();
            assert!(errors.is_empty(), "{package}{text}{errors:?}");
            check_report(&report);
            if *observed == "?" {
                continue;
            }
            let (d, w) = (report.design.units.last().unwrap(), report.units.last().unwrap());
            for name in ["s", "t"] {
                let is_assigned = w.items.iter().any(|i| match i.target.of {
                    Driven::Object(o) => d.unit.objects[o.index()].name.as_str() == name,
                    _ => false,
                });
                assert_eq!(!is_assigned, observed.contains(name), "{name} of\n{package}{text}");
            }
        }
    }
}

/// The type of a signature can be one of an interface package, which typing
/// does not know: the subprogram has the attribute FOREIGN all the same (WS-2,
/// LRM 4.5.3, 7.2).
#[test]
fn a_foreign_subprogram_of_a_generic_type_observes() {
    let of = |attribute: &str| {
        let report = words(&format!(
            "package gt is generic (type t); subtype u is t; end;\n\
             package n is\n\
             generic (package q is new work.gt generic map (<>));\n\
             procedure look(x : q.u);\n{attribute}end;\n\
             package body n is\nprocedure look(x : q.u) is begin end;\nend;\n\
             entity top is port (a : in bit); end;\n\
             architecture rtl of top is\nsignal s : bit;\n\
             package ti is new work.gt generic map (t => bit);\n\
             package ni is new work.n generic map (q => ti);\n\
             begin\ns <= a;\nni.look(a);\nend;\n"
        ));
        let errors = report.diagnostics.iter();
        assert_eq!(errors.filter(|(_, d)| d.severity == Severity::Error).count(), 0);
        check_report(&report);
        report.units.iter().map(|u| u.items.len()).sum::<usize>()
    };
    assert_eq!(of(""), 1);
    assert_eq!(of("attribute foreign of look [q.u] : procedure is \"lib look\";\n"), 0);
}

/// Long expressions, many conditions and wide targets are lowered and
/// printed on a stack of 2 MiB, in a number of entries that grows with the
/// source and not faster (WS-15).
#[test]
fn words_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 250 } else { 4_000 };
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(move || {
            let count = |n: usize| {
                let mut chain = "a".to_owned();
                let (mut arms, mut names, mut choices) = (String::new(), Vec::new(), String::new());
                for k in 0..n {
                    chain += if k % 2 == 0 { " xor b" } else { " xor a" };
                    let _ = write!(arms, "a when i = {k} else ");
                    names.push(format!("s{k}"));
                    let _ = write!(choices, "{} when {k}, ", ["a", "b"][k % 2]);
                }
                let list = names.join(", ");
                let text = format!(
                    "entity top is port (a, b : in bit; i : in natural); end entity;\n\
                     architecture rtl of top is\nsignal {list}, x, y, z : bit;\n\
                     signal w : bit_vector(1 to {n});\n\
                     constant k : bit_vector(1 to {n}) := (others => '1');\nbegin\n\
                     x <= {chain};\ny <= {arms}b;\nwith i select z <= {choices}a when others;\n\
                     ({list}) <= k;\nw <= ({list});\nend architecture;\n"
                );
                let report = words(&text);
                let counts = check_report(&report);
                assert_eq!(counts, Counts::from([("items", 5)]), "{:?}", report.diagnostics.first());
                let w = &report.units[0];
                w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
            };
            let (a, b) = (count(n), count(4 * n));
            assert!(a > 4 * n && b < 5 * a, "{a} entries and {b}");
        })
        .unwrap()
        .join()
        .unwrap();
}

/// Long lists of statements, conditions and nested if statements in a process
/// give entries that grow with the source and not faster, on a stack of 2 MiB
/// (WS-15).
#[test]
fn processes_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 200 } else { 3_000 };
    let run = move || {
        let count = |n: usize| {
            let mut list = [(); 5].map(|()| String::new());
            for k in 0..n {
                let _ = writeln!(list[0], "x := x xor {};", ["a", "b"][k % 2]);
                let _ = writeln!(list[1], "w({}) <= x;", k + 1);
                let _ = writeln!(list[2], "if i = {k} then y <= b; end if;");
                let _ = writeln!(list[3], "{} i = {k} then z <= a;", ["elsif", "if"][usize::from(k == 0)]);
                let _ = writeln!(list[4], "if i = {k} then u({}) <= a; end if; u(i) <= b;", k + 1);
            }
            let [values, parts, defaults, chain, updates] = list;
            // The parser has a limit on this one.
            let nested = "if a then\nv <= b;\n".repeat(60) + &"end if;\n".repeat(60);
            let text = format!(
                "entity top is port (a, b : in bit; i : in natural); end entity;\n\
                 architecture rtl of top is\nsignal v, y, z : bit; signal w, u : bit_vector(1 to {n});\n\
                 begin\nprocess (all) variable x : bit; begin\nx := a;\n{values}{parts}\
                 end process;\nprocess (all) begin\ny <= a;\n{defaults}{chain}else z <= b; end if;\n\
                 v <= a;\n{nested}end process;\nprocess (all) begin\nu <= (others => a);\n\
                 {updates}end process;\nend architecture;\n"
            );
            let report = words(&text);
            let counts = check_report(&report);
            assert_eq!(counts, Counts::from([("items", 3)]), "{:?}", report.diagnostics.last());
            let w = &report.units[0];
            w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 6 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Many registers of one process, long lists of conditions and nested if
/// statements behind an edge, and a condition for each of its branches again
/// give entries that grow with the source and not faster (WS-7, WS-15).
#[test]
fn registers_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 150 } else { 2_000 };
    let run = move || {
        let count = |n: usize| {
            let mut list = [(); 6].map(|()| String::new());
            for k in 0..n {
                let _ = writeln!(list[0], "w({}) <= '0';", k + 1);
                let _ = writeln!(list[1], "if i = {k} then w({}) <= a; end if;", k + 1);
                let _ = writeln!(list[2], "{} i = {k} then y <= a;", ["elsif", "if"][usize::from(k == 0)]);
                let _ = writeln!(list[3], "u(i) <= b; if i = {k} then u({}) <= a; end if;", k + 1);
                let _ = write!(list[4], "s({}) = '1' or ", k + 1);
                let word = ["elsif", "if"][usize::from(k == 0)];
                let _ = writeln!(list[5], "{word} s({}) = '1' then z <= t({});", k + 1, k + 1);
            }
            let [resets, enables, chain, updates, any, each] = list;
            // The parser has a limit on this one.
            let nested = "if a then\nif b then\nv <= b;\n".repeat(30) + &"end if;\nend if;\n".repeat(30);
            let text = format!(
                "entity top is port (a, b, c, r : in bit; i : in natural; s, t : in bit_vector(1 to {n})); \
                 end entity;\narchitecture rtl of top is\nsignal v, y, z : bit; \
                 signal w, u : bit_vector(1 to {n});\nbegin\n\
                 process (all) begin\nif r then\n{resets}elsif rising_edge(c) then\n{enables}end if;\n\
                 end process;\nprocess (all) begin\nif rising_edge(c) then\n{chain}end if;\n{nested}\
                 end if;\nend process;\nprocess begin\nwait until rising_edge(c);\n{updates}end process;\n\
                 process (all) begin\nif {any}rising_edge(c) then\n{each}else z <= a; end if;\nend if;\n\
                 end process;\nend architecture;\n"
            );
            let report = words(&text);
            let counts = check_report(&report);
            assert_eq!(counts, Counts::from([("items", 4)]), "{:?}", report.diagnostics.last());
            let w = &report.units[0];
            assert_eq!(w.items.len(), n + 4);
            w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 6 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// A driver that is `'Z'` in every other element of a long concatenation or
/// aggregate, and long lists of conditions and statements that give `'Z'` give
/// entries that grow with the source and not faster (WS-10, WS-15).
#[test]
fn three_state_drivers_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 100 } else { 2_000 };
    let run = move || {
        let count = |n: usize| {
            let mut list = [(); 5].map(|()| String::new());
            for k in 0..n {
                let to = ["", ", "][usize::from(k > 0)];
                let _ = write!(list[0], "{}'Z' & s({})", ["", " & "][usize::from(k > 0)], k + 1);
                let _ = write!(list[1], "{to}s({}), 'Z'", k + 1);
                let word = ["elsif", "if"][usize::from(k == 0)];
                let _ = writeln!(list[2], "{word} i = {k} then y <= {};", ["a", "'Z'"][k % 2]);
                let _ = writeln!(list[3], "if i = {k} then x := {}; end if;", ["a", "'Z'"][k % 2]);
                let _ = writeln!(list[4], "if i = {k} then u({}) <= a; end if;", k + 1);
            }
            let [joined, listed, chain, values, parts] = list;
            let text = format!(
                "library ieee; use ieee.std_logic_1164.all;\n\
                 entity top is port (a, c : in std_logic; i : in natural; \
                 s : in std_logic_vector(1 to {n})); end entity;\narchitecture rtl of top is\n\
                 signal y, z : std_logic; signal u : std_logic_vector(1 to {n}); \
                 signal v, w : std_logic_vector(1 to {});\nbegin\n\
                 v <= {joined} when c = '1' else (others => 'Z');\n\
                 w <= ({listed}) when c = '1' else (others => a);\n\
                 process (all) begin\n{chain}else y <= 'Z'; end if;\nend process;\n\
                 process (all) variable x : std_logic; begin\nx := 'Z';\n{values}z <= x;\nend process;\n\
                 process (all) begin\nu <= (others => 'Z');\n{parts}end process;\nend architecture;\n",
                2 * n
            );
            let report = words(&text);
            let counts = check_report(&report);
            assert_eq!(counts, Counts::from([("items", 5)]), "{:?}", report.diagnostics.last());
            let w = &report.units[0];
            assert_eq!(w.items.len(), 5 * n + 2);
            w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 6 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Many instances with expressions as actuals, a chain of units and a nest of
/// blocks give entries that grow with the source and not faster (WS-11, WS-15).
#[test]
fn anonymous_signals_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 50 } else { 500 };
    let run = move || {
        let count = |n: usize| {
            // The limits on the depth of the hierarchy and on nesting in the
            // source are below the number of the instances.
            let (deep, nest) = (n / 20, n.div_ceil(80));
            let mut text = String::from(
                "entity e0 is port (i : in bit_vector(1 downto 0); o : out bit); end entity;\n\
                 architecture rtl of e0 is begin o <= i(0); end architecture;\n",
            );
            for k in 1..=deep {
                let _ = writeln!(
                    text,
                    "entity e{k} is port (i : in bit_vector(1 downto 0); o : out bit); end entity;\n\
                     architecture rtl of e{k} is begin\n\
                     u : entity work.e{} port map (i(1) => not i(0), i(0) => inertial i(1), o => o);\n\
                     end architecture;",
                    k - 1
                );
            }
            let _ = write!(
                text,
                "entity top is port (a, b : in bit; q : out bit); end entity;\n\
                 architecture rtl of top is signal s : bit_vector(0 to {n}); begin\n\
                 x : entity work.e{deep} port map (i => a & b, o => q);\n"
            );
            for k in 0..n {
                let _ = writeln!(
                    text,
                    "u{k} : entity work.e0 port map (i(1) => a and s({k}), i(0) => (b), o => s({}));",
                    k + 1
                );
            }
            for k in 0..nest {
                let _ = writeln!(text, "b{k} : block port (p : in bit); port map (p => not a); begin");
            }
            text += &"end block;\n".repeat(nest);
            text += "end architecture;\n";
            let report = words(&text);
            check_report(&report);
            assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics.last());
            let all = report.units.iter().map(|w| w.anonymous.len()).sum::<usize>();
            assert_eq!(all, 2 * deep + 1 + 2 * n + nest);
            let of = report.units.iter().map(|w| w.exprs.len() + w.items.len());
            of.sum::<usize>() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 4 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Many latches and states of one process, a driver that reads all of them, a
/// chain of variables behind an edge, and many signals that are assigned their
/// own value give entries that grow with the source and not faster (WS-8,
/// WS-15).
#[test]
fn latches_and_states_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 150 } else { 2_000 };
    let run = move || {
        let count = |n: usize| {
            let mut list = [(); 5].map(|()| String::new());
            for k in 1..=n {
                let _ = writeln!(list[0], "if i = {k} then w({k}) <= a; end if;");
                let _ = writeln!(list[1], "if a then x({k}) := t({k}); end if;");
                let _ = writeln!(list[2], "{} i = {k} then y <= t({k});", ["elsif", "if"][usize::from(k == 1)]);
                let _ = writeln!(list[3], "x({}) := x({});", n + 1 - k, n - k);
                let _ = writeln!(list[4], "s({k}) <= a when b else s({k});");
            }
            let [latches, stores, chain, shift, own] = list;
            let nested = "if a then\nif b then\nv := c;\n".repeat(30) + &"end if;\nend if;\n".repeat(30);
            let text = format!(
                "entity top is port (a, b, c : in bit; i : in natural; t : in bit_vector(1 to {n})); \
                 end entity;\narchitecture rtl of top is\nsignal y, z, q : bit; \
                 signal w, u, s : bit_vector(1 to {n});\nbegin\n\
                 process (all) begin\n{latches}end process;\n\
                 process (all) variable x : bit_vector(1 to {n}); begin\n{stores}u <= x xor t;\nend process;\n\
                 process (all) begin\n{chain}end if;\nend process;\n\
                 process (c) variable x : bit_vector(0 to {n}); begin\nif rising_edge(c) then\n\
                 z <= x({n});\n{shift}x(0) := a;\nend if;\nend process;\n\
                 process (all) variable v : bit; begin\n{nested}q <= v xor a;\nend process;\n\
                 {own}end architecture;\n"
            );
            let report = words(&text);
            let counts = check_report(&report);
            assert_eq!(counts, Counts::from([("items", n + 5)]), "{:?}", report.diagnostics.last());
            let w = &report.units[0];
            assert_eq!((w.items.len(), w.states.len()), (4 * n + 6, 2 * n + 2));
            w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 6 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Many iterations of a loop, nested loops, many jumps out of one loop and long
/// lists of alternatives give entries that grow with what is executed and not
/// faster (WS-9, WS-15).
#[test]
fn loops_and_cases_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 150 } else { 2_000 };
    let run = move || {
        let count = |n: usize| {
            let mut list = [(); 2].map(|()| String::new());
            for k in 1..=n {
                let _ = writeln!(list[0], "when {k} => y <= t({k});");
                let _ = writeln!(list[1], "exit when i = {k}; x := x xor t({k});");
            }
            let [alternatives, jumps] = list;
            let text = format!(
                "entity top is port (a, b, c : in bit; i : in natural; t : in bit_vector(1 to {n})); \
                 end entity;\narchitecture rtl of top is\nsignal y, z, q, p, o, m : bit; \
                 signal u, s : bit_vector(1 to {n});\nbegin\n\
                 process (all) begin\ncase i is\n{alternatives}when others => y <= b; end case;\n\
                 end process;\n\
                 process (all) variable x : bit; begin\nx := a;\nfor k in t'range loop\n\
                 x := x xor t(k); u(k) <= x;\nend loop;\nz <= x;\nend process;\n\
                 process (all) variable x : bit; begin\nx := a;\nfor k in 1 to {n} / 10 loop\n\
                 for j in 1 to 10 loop\nnext when t(k + j - 1) = b; x := x xor t(k * j);\n\
                 end loop;\nend loop;\nq <= x;\nend process;\n\
                 process (all) variable x : bit; begin\nx := a;\nloop\n{jumps}exit;\nend loop;\n\
                 p <= x;\nend process;\n\
                 process (c) begin\nif rising_edge(c) then\nfor k in t'range loop\n\
                 if t(k) = '1' then o <= a; s(k) <= b; exit; end if;\nend loop;\nend if;\nend process;\n\
                 process (all) variable k : natural; begin\nk := 0;\nm <= a;\nwhile k < {n} loop\n\
                 k := k + 1;\nif t(k) = '1' then m <= b; end if;\nend loop;\nend process;\n\
                 end architecture;\n"
            );
            let report = words(&text);
            let counts = check_report(&report);
            assert_eq!(counts, Counts::from([("items", 6)]), "{:?}", report.diagnostics.last());
            let w = &report.units[0];
            assert_eq!(w.items.len(), 2 * n + 6);
            w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 6 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// Calls behind each other, in each other and of a function by itself give
/// entries that grow with the source and not faster, on a stack of 2 MiB
/// (WS-9, WS-15).
#[test]
fn calls_are_linear_and_need_no_stack() {
    let n = if cfg!(debug_assertions) { 150 } else { 2_000 };
    let run = move || {
        let count = |n: usize| {
            let mut list = String::new();
            for k in 1..=n {
                let _ = writeln!(list, "g(t({k}), x, u({k}));");
                let _ = writeln!(list, "x := f(f(x, a), t({k}));");
            }
            let (open, close) = ("f(".repeat(30), ", b)".repeat(30));
            let text = format!(
                "entity top is port (a, b : in bit; t : in bit_vector(1 to {n})); end entity;\n\
                 architecture rtl of top is\nsignal y, z, q : bit; signal u : bit_vector(1 to {n});\n\
                 function f(p, r : bit) return bit is begin\n\
                 if p = '1' then return r; end if;\nreturn p xor r;\nend function;\n\
                 function s(v : bit_vector; k : natural) return bit is begin\n\
                 if k = 0 then return '0'; end if;\nreturn s(v, k - 1) xor v(k);\nend function;\n\
                 procedure g(p : bit; variable r : inout bit; signal o : out bit) is begin\n\
                 r := r xor p; o <= r;\nend procedure;\nbegin\n\
                 y <= {open}a{close};\n\
                 z <= s(t, {n});\n\
                 process (all) variable x : bit; begin\nx := a;\n{list}q <= x;\nend process;\n\
                 end architecture;\n"
            );
            let report = words(&text);
            let counts = check_report(&report);
            assert_eq!(counts, Counts::from([("items", 3)]), "{:?}", report.diagnostics.last());
            let w = &report.units[0];
            assert_eq!(w.items.len(), n + 3);
            w.exprs.len() + w.items.len() + dump::word(&report).len() / 40
        };
        let (a, b) = (count(n), count(4 * n));
        assert!(a > 6 * n && b < 5 * a, "{a} entries and {b}");
    };
    let thread = std::thread::Builder::new().stack_size(2 << 20);
    thread.spawn(run).unwrap().join().unwrap();
}

/// An assertion in a procedure is one of the process, however often that calls
/// it (WS-5, WS-9).
#[test]
fn an_assertion_in_a_procedure_is_listed_once() {
    let report = words(
        "entity top is port (a, b : in bit; y : out bit); end entity;\n\
         architecture rtl of top is\n\
         procedure check(x : bit) is begin assert x = '1'; end procedure;\nbegin\n\
         process (all) begin check(a); check(b); y <= a; end process;\nend architecture;\n",
    );
    assert_eq!(check_report(&report), Counts::from([("items", 1)]));
    assert_eq!(report.units[0].processes[0].assertions.len(), 1);
}

/// The JSON form of every table and variant, those of later versions of the
/// tool too: the unit is built by hand (WS-4, WS-13).
#[test]
fn words_have_a_json_form() {
    use downto::word::{
        Alternative, Anonymous, AnonymousId, Arm, Assignment, Associated, Clock, Delay, EarlyRead, Edge, EdgeDirection, Expr, Forced, Initial, Item, ItemId,
        Mechanism, Off, Part, Process, Refusal, RefusalId, Signal, Source, Start, State, StateId,
        Step, Target, Merge, Rule,
    };
    // The ids below are of entries this design has.
    let mut report = words(
        "package p is signal s0, s1 : bit; end;\n\
         entity top is port (p0, p1, p2, p3, p4 : in bit); end;\n\
         architecture rtl of top is signal x, y : bit; begin\n\
         x <= work.p.s0;\ny <= work.p.s1;\nend;\n",
    );
    let (at, ty) = (design::SpanId(0), TypeId(0));
    let e = ExprId;
    let expr = |kind| Expr {
        ty,
        kind,
        span: at,
        call: None,
    };
    let range = Range {
        left: 3,
        direction: Direction::Downto,
        right: 0,
    };
    let state = Driven::State(StateId(0));
    let item = |kind, start, delay| Item {
        process: design::ProcessId(0),
        target: Target {
            of: state,
            part: vec![Selector::Index(vec![2]), Selector::Field(1), Selector::Slice(range)],
        },
        ty,
        settled: matches!(kind, ItemKind::Assign { .. }),
        kind,
        start,
        delay,
        spans: vec![at],
    };
    let initial = |given| Initial {
        value: Value::Integer(1),
        given,
    };
    let arm = Arm {
        condition: e(1),
        value: e(2),
    };
    let edge = |direction| Edge {
        clock: e(0),
        direction,
        from: vec![2, 6],
        to: vec![3, 7],
    };
    let clock = |direction, driven| Clock {
        edge: edge(direction),
        data: e(3),
        driven,
        span: at,
    };
    let reasons = [
        Reason::Unknown,
        Reason::Postponed,
        Reason::Foreign,
        Reason::SideEffect,
        Reason::Force,
        Reason::Attribute,
        Reason::Type,
        Reason::Wait,
        Reason::Loop,
        Reason::Limit,
        Reason::Delay,
        Reason::Disconnection,
        Reason::Clock,
        Reason::Sensitivity,
        Reason::Unsettled,
        Reason::StateMix,
        Reason::StoredOff,
        Reason::Activity,
        Reason::Resolution,
    ];
    let refusal = |of, reason| Refusal {
        of,
        reason,
        span: at,
        message: "m".into(),
        unknown: None,
        drivers: Vec::new(),
    };
    let object = design::Object {
        name: report.design.units[0].unit.objects[0].name.clone(),
        kind: ObjectKind::Signal {
            resolution: design::Resolution::Unresolved,
            guarded: None,
        },
        ty: Known::Known(ty),
        init: None,
        region: design::RegionId(0),
        package: None,
        span: at,
    };
    report.units[0] = WordUnit {
        types: Vec::new(),
        states: vec![State {
            variable: ObjectId(4),
            part: Vec::new(),
            ty,
            process: design::ProcessId(1),
            span: at,
        }],
        exprs: vec![
            expr(ExprKind::Design(design::ExprKind::Value(Value::Null))),
            expr(ExprKind::State(StateId(0))),
            Expr {
                call: Some(at),
                ..expr(ExprKind::Hold)
            },
            expr(ExprKind::Select {
                arms: vec![arm],
                otherwise: e(0),
            }),
            expr(ExprKind::Case {
                matching: true,
                selector: e(0),
                alternatives: vec![Alternative {
                    choices: vec![Choice::Others],
                    value: e(1),
                }],
            }),
            expr(ExprKind::Update {
                base: e(0),
                part: vec![
                    Step::Index(vec![e(1)]),
                    Step::Slice(Bounds::Static(range)),
                    Step::Slice(Bounds::Dynamic(DynamicRange::Bounds {
                        left: e(0),
                        direction: Direction::Downto,
                        right: e(1),
                    })),
                    Step::Field(1),
                ],
                value: e(2),
            }),
        ],
        items: vec![
            item(ItemKind::Assign { data: e(0) }, Start::Run, None),
            item(
                ItemKind::Register {
                    asynchronous: vec![arm],
                    clocks: vec![
                        clock(EdgeDirection::Rising, false),
                        clock(EdgeDirection::Falling, true),
                    ],
                    initial: initial(true),
                },
                Start::Wait(vec![e(0)]),
                Some(Delay {
                    after: 5,
                    mechanism: Mechanism::Transport,
                }),
            ),
            item(
                ItemKind::Latch {
                    enable: e(1),
                    data: e(2),
                    initial: initial(false),
                },
                Start::Run,
                Some(Delay {
                    after: 5,
                    mechanism: Mechanism::Inertial { reject: 2 },
                }),
            ),
            item(
                ItemKind::Tristate {
                    enable: e(1),
                    data: e(2),
                    off: Off::HighImpedance,
                },
                Start::Run,
                None,
            ),
            item(
                ItemKind::Tristate {
                    enable: e(1),
                    data: e(2),
                    off: Off::Null,
                },
                Start::Run,
                None,
            ),
        ],
        signals: vec![Signal {
            signal: Driven::Global(design::GlobalId(1)),
            sources: vec![
                Source::Item(ItemId(0)),
                Source::Process(design::ProcessId(1)),
                Source::Block {
                    region: design::RegionId(1),
                    connection: 2,
                },
                Source::Instance {
                    instance: design::InstanceId(2),
                    connection: 3,
                },
                Source::External {
                    instance: ":top:u(1)".into(),
                    by: ":top".into(),
                },
                Source::Unknown,
            ],
            forced: Forced {
                driving: true,
                effective: false,
            },
            resolution: Rule::Fields(vec![
                Rule::Unresolved,
                Rule::Elements(Box::new(Rule::Resolved)),
                Rule::Function {
                    function: design::DeclarationId(0),
                    values: vec![Value::Integer(0), Value::Integer(1)],
                    merges: vec![
                        Merge { value: None, next: vec![Some(1), Some(1)] },
                        Merge { value: Some(Value::Integer(1)), next: vec![None, Some(1)] },
                    ],
                },
                Rule::Refused(RefusalId(19)),
            ]),
        }],
        processes: vec![
            Process {
                outcome: Outcome::Items((0..5).map(ItemId).collect()),
                assertions: vec![at],
                early: vec![EarlyRead {
                    variable: ObjectId(0),
                    read: at,
                    assigned: at,
                }],
            },
            Process {
                outcome: Outcome::Refused(RefusalId(0)),
                assertions: Vec::new(),
                early: Vec::new(),
            },
        ],
        anonymous: vec![
            Anonymous {
                of: Associated::Block {
                    region: design::RegionId(1),
                    connection: 2,
                },
                object: object.clone(),
                outcome: Assignment::Items(Vec::new()),
            },
            Anonymous {
                of: Associated::Instance {
                    instance: design::InstanceId(2),
                    connection: 3,
                },
                object,
                outcome: Assignment::Refused(RefusalId(20)),
            },
        ],
        refusals: reasons
            .iter()
            .map(|r| refusal(Refused::Process(design::ProcessId(1)), *r))
            .chain([
                refusal(Refused::Signal(Driven::Object(ObjectId(2))), Reason::Resolution),
                refusal(Refused::Anonymous(AnonymousId(1)), Reason::Activity),
                refusal(Refused::Instance(design::InstanceId(2)), Reason::Unknown),
                refusal(Refused::Block(design::RegionId(1)), Reason::Unknown),
            ])
            .collect(),
        pending: vec![Part::Signals],
    };
    let json = dump::word_json(&report);
    let span = {
        let s = report.design.units[0].span(at);
        format!("[{},{},{}]", s.file, s.start, s.end)
    };
    let tail = json.split_once(",\"types\":[],\"states\":").unwrap().1;
    let tail = tail.replace(&span, "@");
    let items = |list: &[(&str, &str, &str)]| {
        let of = |(kind, start, delay): &(&str, &str, &str)| {
            format!(
                "{{\"process\":0,\"target\":{{\"of\":{{\"state\":0}},\"part\":[{{\"index\":[2]}},\
                 {{\"field\":1}},{{\"slice\":[3,\"downto\",0]}}]}},\"type\":0,\"kind\":{kind},\
                 \"start\":{start},\"delay\":{delay},\"settled\":{},\"spans\":[@]}}",
                kind.starts_with("{\"assign\"")
            )
        };
        list.iter().map(of).collect::<Vec<_>>().join(",")
    };
    let expr = |list: &[(&str, &str)]| {
        let of = |(kind, call): &(&str, &str)| {
            format!("{{\"type\":0,\"kind\":{kind},\"span\":@,\"call\":{call}}}")
        };
        list.iter().map(of).collect::<Vec<_>>().join(",")
    };
    let names = [
        "unknown", "postponed", "foreign", "side_effect", "force", "attribute", "type", "wait",
        "loop", "limit", "delay", "disconnection", "clock", "sensitivity", "unsettled",
        "state_mix", "stored_off", "activity", "resolution",
    ];
    for (i, (r, n)) in reasons.iter().zip(names).enumerate() {
        assert_eq!((r.word(), r.code()), (n, format!("DT07{i:02}").as_str()));
    }
    let refused = |of: &str, reason: &str| {
        format!(
            "{{\"of\":{of},\"reason\":\"{reason}\",\"span\":@,\"message\":\"m\",\"unknown\":null,\
             \"drivers\":[]}}"
        )
    };
    let mut refusals: Vec<String> = names.map(|n| refused("{\"process\":1}", n)).into();
    refusals.push(refused("{\"signal\":{\"object\":2}}", "resolution"));
    refusals.push(refused("{\"anonymous\":1}", "activity"));
    refusals.push(refused("{\"instance\":2}", "unknown"));
    refusals.push(refused("{\"block\":1}", "unknown"));
    let expected = [
        "[{\"variable\":4,\"part\":[],\"type\":0,\"process\":1,\"span\":@}]".to_owned(),
        format!(
            "\"exprs\":[{}]",
            expr(&[
                ("{\"design\":{\"value\":\"null\"}}", "null"),
                ("{\"state\":0}", "null"),
                ("\"hold\"", "@"),
                (
                    "{\"select\":{\"arms\":[{\"condition\":1,\"value\":2}],\"otherwise\":0}}",
                    "null"
                ),
                (
                    "{\"case\":{\"matching\":true,\"selector\":0,\"alternatives\":\
                     [{\"choices\":[\"others\"],\"value\":1}]}}",
                    "null"
                ),
                (
                    "{\"update\":{\"base\":0,\"part\":[{\"index\":[1]},\
                     {\"slice\":{\"static\":[3,\"downto\",0]}},\
                     {\"slice\":{\"dynamic\":{\"bounds\":{\"left\":0,\"direction\":\"downto\",\"right\":1}}}},\
                     {\"field\":1}],\"value\":2}}",
                    "null"
                ),
            ])
        ),
        format!(
            "\"items\":[{}]",
            items(&[
                ("{\"assign\":{\"data\":0}}", "\"run\"", "null"),
                (
                    "{\"register\":{\"asynchronous\":[{\"condition\":1,\"value\":2}],\"clocks\":\
                     [{\"edge\":{\"clock\":0,\"direction\":\"rising\",\"from\":[2,6],\"to\":[3,7]},\
                     \"data\":3,\"driven\":false,\"span\":@},\
                     {\"edge\":{\"clock\":0,\"direction\":\"falling\",\"from\":[2,6],\"to\":[3,7]},\
                     \"data\":3,\"driven\":true,\"span\":@}],\
                     \"initial\":{\"value\":1,\"given\":true}}}",
                    "{\"wait\":[0]}",
                    "{\"after\":5,\"mechanism\":\"transport\"}"
                ),
                (
                    "{\"latch\":{\"enable\":1,\"data\":2,\
                     \"initial\":{\"value\":1,\"given\":false}}}",
                    "\"run\"",
                    "{\"after\":5,\"mechanism\":{\"inertial\":{\"reject\":2}}}"
                ),
                (
                    "{\"tristate\":{\"enable\":1,\"data\":2,\"off\":\"high_impedance\"}}",
                    "\"run\"",
                    "null"
                ),
                (
                    "{\"tristate\":{\"enable\":1,\"data\":2,\"off\":\"null\"}}",
                    "\"run\"",
                    "null"
                ),
            ])
        ),
        "\"signals\":[{\"signal\":{\"global\":1},\"sources\":[{\"item\":0},{\"process\":1},\
         {\"block\":{\"region\":1,\"connection\":2}},\
         {\"instance\":{\"instance\":2,\"connection\":3}},\
         {\"external\":{\"instance\":\":top:u(1)\",\"by\":\":top\"}},\"unknown\"],\"forced\":{\"driving\":true,\"effective\":false},\
         \"resolution\":{\"fields\":[\"unresolved\",{\"elements\":\"resolved\"},\
         {\"function\":{\"function\":0,\"values\":[0,1],\
         \"merges\":[{\"value\":null,\"next\":[1,1]},{\"value\":1,\"next\":[null,1]}]}},{\"refused\":19}]}}]"
            .into(),
        "\"processes\":[{\"outcome\":{\"items\":[0,1,2,3,4]},\"assertions\":[@],\
         \"early\":[{\"variable\":0,\"read\":@,\"assigned\":@}]},\
         {\"outcome\":{\"refused\":0},\"assertions\":[],\"early\":[]}]"
            .into(),
        "\"anonymous\":[{\"of\":{\"block\":{\"region\":1,\"connection\":2}},\"object\":OBJECT,\
         \"outcome\":{\"items\":[]}},{\"of\":{\"instance\":{\"instance\":2,\"connection\":3}},\
         \"object\":OBJECT,\"outcome\":{\"refused\":20}}]"
            .replace(
                "OBJECT",
                "{\"name\":\"p0\",\"kind\":{\"signal\":{\"resolution\":\"unresolved\",\
                 \"guarded\":null}},\"type\":0,\"init\":null,\"region\":0,\"package\":null,\
                 \"span\":@}",
            ),
        format!("\"refusals\":[{}]", refusals.join(",")),
        "\"pending\":[\"signals\"]}]}\n".into(),
    ];
    assert_eq!(tail, expected.join(","));

    let text = dump::word(&report);
    let tail = text.split_once("items 0, 1, 2, 3, 4\n").unwrap().1;
    let (tail, at) = (tail.replace("state 0(2).1(3 downto 0) : type 0", "T"), "t.vhd:46..49");
    let expected = "    read before assigned: p0 at @, assigned at @
    item 0: assign T, start run, settled, from @
      data: null
    item 1: register T, start wait on null, transport after 5 fs, from @
      async state 0: hold
      rising null from 2 6 to 3 7: expr 3
      falling null from 2 6 to 3 7 driven by an item: expr 3
      initial: 1, given
    item 2: latch T, start run, reject 2 fs inertial after 5 fs, from @
      enable: state 0
      data: hold
      initial: 1, default
    item 3: tristate T, start run, from @
      enable: state 0
      data: hold
      off: 'Z'
    item 4: tristate T, start run, from @
      enable: state 0
      data: hold
      off: null
    left out: assertion at @
";
    assert_eq!(tail.split_once("  process ").unwrap().0, expected.replace('@', at));
}
