//! The table of the signals with their sources and resolution (WS-10).
use super::*;
use super::guards::RESOLVED;
use downto::word::{Forced, Rule, Source, Target};

/// How many signals of `report` are refused by reason.
pub fn refused(report: &WordReport) -> Counts<'static> {
    let mut counts = Counts::new();
    for r in report.units.iter().flat_map(|w| &w.refusals) {
        if matches!(r.of, Refused::Signal(_)) {
            *counts.entry(r.reason.word()).or_default() += 1;
        }
    }
    counts
}

/// Check the table of a unit against its items and refusals, and give the
/// number of signals that are refused, which stand after `refused` others.
pub fn check(
    d: &DesignUnit,
    w: &WordUnit,
    refused: usize,
    warnings: &HashSet<(usize, usize, &str)>,
) -> usize {
    if !w.pending.is_empty() {
        assert!(w.signals.is_empty() && w.items.is_empty());
        return 0;
    }
    assert!(w.signals.windows(2).all(|p| p[0].signal < p[1].signal));
    let mut items = HashMap::new();
    let mut processes = HashSet::new();
    let mut next = refused;
    for s in &w.signals {
        assert!(s.sources.windows(2).all(|p| p[0] < p[1]), "{s:?}");
        assert!(!s.sources.is_empty() || s.forced != Forced::default());
        for x in &s.sources {
            match x {
                Source::Item(i) => {
                    assert_eq!(w.items[i.index()].target.of, s.signal);
                    assert!(items.insert(*i, s.signal).is_none());
                }
                Source::Process(p) => {
                    let outcome = &w.processes[p.index()].outcome;
                    assert!(matches!(outcome, Outcome::Refused(_)), "{} has no item for {s:?}", p.0);
                    processes.insert((s.signal, *p));
                }
                Source::Block { region, connection } => {
                    let design::RegionKind::Block { connections, .. } =
                        &d.unit.regions[region.index()].kind
                    else {
                        panic!("{s:?}");
                    };
                    assert!((*connection as usize) < connections.len());
                }
                Source::Instance { instance, connection } => {
                    let x = &d.unit.instances[instance.index()];
                    assert!((*connection as usize) < x.connections.len());
                }
                Source::External { instance, by } => {
                    assert!(matches!(s.signal, Driven::Object(_)), "{s:?}");
                    assert!(instance != by && instance.starts_with(':') && by.starts_with(':'));
                }
                Source::Unknown => {}
            }
        }
        let mut todo = vec![&s.resolution];
        while let Some(r) = todo.pop() {
            match r {
                Rule::Unresolved | Rule::Resolved => {}
                Rule::Elements(r) => todo.push(r),
                Rule::Fields(list) => todo.extend(list),
                Rule::Refused(r) => {
                    assert_eq!(r.index(), next);
                    next += 1;
                    let r = &w.refusals[r.index()];
                    assert_eq!(r.of, Refused::Signal(s.signal));
                    let at = d.span(r.span);
                    let key = (at.start, at.end, r.reason.code());
                    assert!(warnings.contains(&key), "no warning: {}", r.message);
                }
                Rule::Function { values, merges, .. } => {
                    assert!(!merges.is_empty());
                    let mut reached = vec![false; merges.len()];
                    reached[0] = true;
                    for m in merges {
                        assert_eq!(m.next.len(), values.len());
                        m.next.iter().flatten().for_each(|n| reached[*n as usize] = true);
                    }
                    assert!(reached.iter().all(|r| *r));
                }
            }
        }
    }
    for (i, item) in w.items.iter().enumerate() {
        let is_state = matches!(item.target.of, Driven::State(_));
        let listed = items.contains_key(&downto::word::ItemId(i as u32));
        assert_eq!(listed, !is_state && !is_null(&item.target), "{item:?}");
    }
    // What a process that is refused would drive is there too.
    for r in &w.refusals {
        if let Refused::Process(p) = r.of {
            for t in r.drivers.iter().filter(|t| !is_null(t)) {
                // A subprogram outside of the process forces it without a driver.
                let forced = w.signals.iter().any(|s| s.signal == t.of && s.forced != Forced::default());
                assert!(forced || processes.contains(&(t.of, p)), "{t:?} is not listed");
            }
        }
    }
    next - refused
}

/// Whether it is in a null slice, which has no element that could have a
/// driver.
fn is_null(target: &Target) -> bool {
    let is_null = |s: &Selector| matches!(s, Selector::Slice(r) if values(r).is_empty());
    target.part.iter().any(is_null)
}

/// The resolution functions of the generated designs: each folds its values
/// with a table from a first value.
struct Fold {
    table: [[usize; 3]; 3],
    first: usize,
    /// It returns what it has after this one. That for a record does not.
    last: Option<usize>,
    is_reversed: bool,
    /// It returns a single value.
    is_single: bool,
    /// It has a statement that no execution comes to, by which it is not taken
    /// for a fold.
    has_exit: bool,
    /// What it gives for this number of values whatever they are, and the form
    /// in which it asks for the number.
    fixed: Option<(usize, usize, usize)>,
}

impl Fold {
    fn of(&self, list: &[usize], is_record: bool) -> usize {
        if let ([v], true) = (list, self.is_single) {
            return *v;
        }
        if let Some((_, v, _)) = self.fixed.filter(|f| f.0 == list.len()) {
            return v;
        }
        let mut list = list.to_vec();
        if self.is_reversed {
            list.reverse();
        }
        let mut value = self.first;
        for v in list {
            value = self.table[value][v];
            if self.last == Some(v) && !is_record {
                break;
            }
        }
        value
    }

    /// The body of the function with this name, for a parameter `s` and a
    /// variable `r`, whose elements at each of `parts` it folds.
    fn body(&self, parts: &[&str], is_record: bool) -> String {
        let mut out = String::new();
        if matches!(self.fixed, Some((_, _, 3))) {
            out.push_str("function len return natural is begin return s'length; end function;\n");
        }
        out.push_str("begin\n");
        if self.is_single {
            out.push_str("if s'length = 1 then return s(s'low); end if;\n");
        }
        if let Some((n, v, form)) = self.fixed {
            let is_it = match form {
                0 => format!("s'length = {n}"),
                1 => format!("{n} - s'length = 0"),
                2 => format!("not (1 - s'length /= 1 - {n})"),
                _ => format!("len = {n}"),
            };
            let value = if is_record { format!("(k{v}, k{v})") } else { format!("k{v}") };
            let _ = writeln!(out, "if {is_it} then return {value}; end if;");
        }
        let range = if self.is_reversed { "reverse_range" } else { "range" };
        let _ = writeln!(out, "for i in s'{range} loop");
        let each: Vec<String> = parts.iter().map(|p| format!("t(r{p}, s(i){p})")).collect();
        let _ = match is_record {
            true => writeln!(out, "r := ({});", each.join(", ")),
            false => writeln!(out, "r := {};", each[0]),
        };
        if let (Some(v), false) = (self.last, is_record) {
            let _ = writeln!(out, "if s(i) = k{v} then return r; end if;");
        }
        if self.has_exit {
            out.push_str("exit when r /= r;\n");
        }
        out.push_str("end loop;\nreturn r;\nend function;\n");
        out
    }

    /// Whether `n` values give the same in every order.
    fn is_symmetric(&self, n: usize, is_record: bool) -> bool {
        let mut all = (0..3usize.pow(n as u32)).map(|x| {
            (0..n as u32).map(|i| x / 3usize.pow(i) % 3).collect::<Vec<_>>()
        });
        let mut known: HashMap<Vec<usize>, usize> = HashMap::new();
        all.all(|list| {
            let v = self.of(&list, is_record);
            let mut key = list;
            key.sort_unstable();
            *known.entry(key).or_insert(v) == v
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    Scalar,
    /// An array whose elements are resolved.
    Array,
    /// A record that is resolved as a whole, and one whose elements are.
    Whole,
    Record,
    Logic,
}

impl Shape {
    fn count(self) -> usize {
        match self {
            Shape::Scalar | Shape::Logic => 1,
            Shape::Array => 3,
            Shape::Whole | Shape::Record => 2,
        }
    }

    /// Its subtype, and its type.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Shape::Scalar => ("f lv", "lv"),
            Shape::Array => ("(f) lvs(0 to 2)", "lvs(0 to 2)"),
            Shape::Whole => ("fr rec", "rec"),
            Shape::Record => ("(a f, b f) rec", "rec"),
            Shape::Logic => ("std_logic", "std_logic"),
        }
    }

    fn part(self, i: usize) -> String {
        match self {
            Shape::Array => format!("({i})"),
            Shape::Whole | Shape::Record => format!(".{}", ["a", "b"][i]),
            _ => String::new(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum By {
    /// A process, which has items or is refused.
    Process,
    Refused,
    Block,
    Instance,
}

/// A source of a signal, of some of its elements.
struct From {
    by: By,
    at: Vec<usize>,
    /// What it has now, and what it had last while it was not off.
    now: Option<Vec<i64>>,
    last: Vec<i64>,
}

/// The value that the rule gives an element or composite for the values of its
/// sources, none if they are none and the rule does not say.
fn apply(r: &Rule, at: std::ops::Range<usize>, list: &[Vec<Option<i64>>]) -> Option<Vec<i64>> {
    match r {
        Rule::Resolved => {
            let v = list.iter().filter_map(|l| l[at.start]);
            Some(vec![v.reduce(|a, b| table(&RESOLVED, a, b)).unwrap_or(4)])
        }
        Rule::Function { values, merges, .. } => {
            let plain = |v: &Value| match v {
                Value::Integer(i) => vec![*i],
                Value::Record(l) => l.iter().map(|v| match v {
                    Value::Integer(i) => *i,
                    v => panic!("{v:?}"),
                }).collect(),
                v => panic!("{v:?}"),
            };
            let one = |l: &Vec<Option<i64>>| l[at.clone()].iter().copied().collect::<Option<Vec<i64>>>();
            let place = |v: Vec<i64>| values.iter().position(|x| plain(x) == v).unwrap();
            let mut at = 0;
            for v in list.iter().filter_map(one) {
                at = merges[at].next[place(v)].unwrap() as usize;
            }
            Some(plain(merges[at].value.as_ref()?))
        }
        r => panic!("{r:?}"),
    }
}

/// The elements that a part of a signal has.
fn places(part: &[Selector], shape: Shape) -> Vec<usize> {
    match part {
        [] => (0..shape.count()).collect(),
        [Selector::Index(i)] => vec![i[0] as usize],
        [Selector::Field(i)] => vec![*i as usize],
        [Selector::Slice(r)] => (r.left as usize..=r.right as usize).collect(),
        p => panic!("{p:?}"),
    }
}

/// The table gives each signal the value that its sources have by the language,
/// whatever they have, and refuses a function whose result depends on their
/// order. `WORD_SEED` and `WORD_TABLES` run others.
#[test]
fn the_table_gives_the_values_of_signals() {
    let count = number("WORD_TABLES", if cfg!(debug_assertions) { 200 } else { 2000 });
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0014);
    let inputs: Vec<u64> = (0..count).collect();
    let results = pool::map(&inputs, |i| format!("design {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let mut found: BTreeMap<String, usize> = BTreeMap::new();
        let mut fold = Fold {
            table: [[0; 3]; 3],
            first: rng.below(3),
            last: (rng.below(4) == 0).then(|| rng.below(3)),
            is_reversed: rng.below(3) == 0,
            is_single: rng.below(4) == 0,
            has_exit: rng.below(4) == 0,
            fixed: (rng.below(3) == 0).then(|| (1 + rng.below(3), rng.below(3), rng.below(4))),
        };
        let form = rng.below(4);
        for i in 0..3 {
            for k in 0..3 {
                fold.table[i][k] = match form {
                    0 | 1 => i.max(k),
                    2 if k < i => fold.table[k][i],
                    _ => rng.below(3),
                };
            }
        }
        if form == 0 {
            (fold.first, fold.last) = (0, fold.last.map(|_| 2));
        }
        let rows: Vec<String> = (fold.table.iter())
            .map(|r| format!("({})", r.map(|v| format!("k{v}")).join(", ")))
            .collect();
        let mut text = format!(
            "library ieee; use ieee.std_logic_1164.all;\npackage p is\ntype lv is (k0, k1, k2);\n\
             type lvs is array (natural range <>) of lv;\nfunction f(s : lvs) return lv;\n\
             type rec is record a, b : lv; end record;\n\
             type recs is array (natural range <>) of rec;\nfunction fr(s : recs) return rec;\n\
             end package;\npackage body p is\ntype tab is array (lv, lv) of lv;\n\
             constant t : tab := ({});\nfunction f(s : lvs) return lv is\n\
             variable r : lv := k{first};\n{one}\
             function fr(s : recs) return rec is\nvariable r : rec := (k{first}, k{first});\n{two}\
             end package body;\n",
            rows.join(", "),
            first = fold.first,
            one = fold.body(&[""], false),
            two = fold.body(&[".a", ".b"], true),
        );
        for (name, ty) in [("lv", "lv"), ("lvs", "lvs(0 to 2)"), ("rec", "rec"), ("std_logic", "std_logic")] {
            let _ = writeln!(
                text,
                "library ieee; use ieee.std_logic_1164.all; use work.p.all;\n\
                 entity leaf_{name} is port (i : in {ty}; o : out {ty}); end entity;\n\
                 architecture rtl of leaf_{name} is begin o <= i; end architecture;"
            );
        }
        text.push_str(
            "library ieee; use ieee.std_logic_1164.all; use work.p.all;\nentity top is end entity;\n\
             architecture rtl of top is\n",
        );
        let mut statements = String::new();
        let mut signals: Vec<(Shape, &str, Vec<From>)> = Vec::new();
        for s in 0..4 {
            let shapes = [Shape::Scalar, Shape::Array, Shape::Whole, Shape::Record, Shape::Logic];
            let shape = shapes[rng.below(5)];
            let kind = ["", " bus", " register"][rng.below(3)];
            let n = shape.count();
            let (subtype, ty) = shape.names();
            let _ = writeln!(text, "signal s{s} : {subtype}{kind};");
            let mut list = Vec::new();
            for j in 0..1 + rng.below(3) {
                let by = [By::Process, By::Process, By::Refused, By::Block, By::Instance][rng.below(5)];
                let at: Vec<usize> = match (shape, rng.below(3)) {
                    (Shape::Array | Shape::Record, 0) => vec![rng.below(n)],
                    (Shape::Array, 1) => vec![0, 1],
                    _ => (0..n).collect(),
                };
                let (g, v) = (format!("g{s}_{j}"), format!("v{s}_{j}"));
                let _ = writeln!(text, "signal {g} : boolean; signal {v} : {ty};");
                // The parts by which the source is written.
                let slice = shape == Shape::Array && at.len() == 2;
                let parts: Vec<String> = match at.len() == n && (n == 1 || rng.below(2) == 0) {
                    true => vec![String::new()],
                    false if slice => vec!["(0 to 1)".into()],
                    false => at.iter().map(|i| shape.part(*i)).collect(),
                };
                let set = |value: Option<&str>| -> String {
                    let each = parts.iter().map(|p| match value {
                        Some(v) => format!("s{s}{p} <= {v}{p}; "),
                        None => format!("s{s}{p} <= null; "),
                    });
                    each.collect()
                };
                let name = ty.split('(').next().unwrap();
                let is_part = at.len() < n;
                let actual = |i: &usize| format!("s{s}{}", shape.part(*i));
                let map: Vec<String> = match parts.as_slice() {
                    _ if is_part => at.iter().map(actual).collect(),
                    [p] if p.is_empty() => vec![format!("o => s{s}")],
                    _ => at.iter().map(|i| format!("o{} => {}", shape.part(*i), actual(i))).collect(),
                };
                let _ = match by {
                    By::Process if kind.is_empty() => {
                        writeln!(statements, "p{s}_{j} : process (all) begin {}end process;", set(Some(&v)))
                    }
                    By::Process => writeln!(
                        statements,
                        "p{s}_{j} : process (all) begin if {g} then {}else {}end if; end process;",
                        set(Some(&v)),
                        set(None)
                    ),
                    By::Refused => writeln!(
                        statements,
                        "p{s}_{j} : process begin {}wait for 1 ns; {}wait for 1 ns; end process;",
                        set(Some(&v)),
                        set(if kind.is_empty() { Some(&v) } else { None })
                    ),
                    By::Block if is_part => {
                        let ports: Vec<String> = at.iter().map(|i| format!("o{i} : out lv")).collect();
                        let body: String =
                            at.iter().map(|i| format!("o{i} <= {v}{}; ", shape.part(*i))).collect();
                        writeln!(
                            statements,
                            "b{s}_{j} : block is port ({}); port map ({}); begin {body}end block;",
                            ports.join("; "),
                            map.join(", ")
                        )
                    }
                    By::Block => writeln!(
                        statements,
                        "b{s}_{j} : block is port (o : out {ty}); port map ({}); begin o <= {v}; end block;",
                        map.join(", ")
                    ),
                    // One instance for each element, which are sources apart.
                    By::Instance if is_part => {
                        let mut out = String::new();
                        for (i, m) in at.iter().zip(&map) {
                            let _ = writeln!(
                                out,
                                "i{s}_{j}_{i} : entity work.leaf_lv port map (i => {v}{}, o => {m});",
                                shape.part(*i)
                            );
                        }
                        write!(statements, "{out}")
                    }
                    By::Instance => writeln!(
                        statements,
                        "i{s}_{j} : entity work.leaf_{name} port map (i => {v}, {});",
                        map.join(", ")
                    ),
                };
                *found.entry(format!("{by:?}")).or_default() += 1;
                list.push(From { by, at, now: None, last: vec![0; n] });
            }
            signals.push((shape, kind, list));
        }
        let text = format!("{text}begin\n{statements}end architecture;\n");
        let s = r.load(&[("t.vhd", "work", &text)]);
        let report = s.word(&ElabRequest::new("work", "top"), WordLimits::default()).unwrap();
        for (_, d) in &report.diagnostics {
            assert!(d.severity != Severity::Error, "{}\n{text}", d.message);
        }
        check_report(&report);
        let shown = || format!("{text}\n{}", dump::word(&report));
        let top = report.design.top.unwrap().index();
        let (d, w) = (&report.design.units[top], &report.units[top]);
        for (s, (shape, kind, list)) in signals.iter_mut().enumerate() {
            let shape = *shape;
            let name = format!("s{s}");
            let of = d.unit.objects.iter().position(|o| o.name.as_str() == name).unwrap();
            let of = Driven::Object(ObjectId(of as u32));
            let entry = w.signals.iter().find(|x| x.signal == of).unwrap();
            assert_eq!(entry.forced, Forced::default());
            // The number of the source that a label stands for.
            let source = |label: &str| label.split('_').nth(1).unwrap().parse::<usize>().unwrap();
            let label = |p: design::ProcessId| {
                source(d.unit.processes[p.index()].label.as_ref().unwrap().as_str())
            };
            // By source: what the table says that it has, and the elements that an
            // item keeps while the driver is off.
            let mut has: Vec<Vec<usize>> = vec![Vec::new(); list.len()];
            let mut keeps = vec![HashSet::new(); list.len()];
            let actual = |c: &design::Connection| {
                let mut e = c.actual.unwrap();
                let mut part = Vec::new();
                loop {
                    e = match &d.unit.exprs[e.index()].kind {
                        design::ExprKind::Field { prefix, field } => {
                            part.push(*field as usize);
                            *prefix
                        }
                        design::ExprKind::Index { prefix, indexes } => {
                            let design::ExprKind::Value(Value::Integer(i)) =
                                d.unit.exprs[indexes[0].index()].kind
                            else {
                                panic!("{}", shown());
                            };
                            part.push(i as usize);
                            *prefix
                        }
                        design::ExprKind::Object(o) => {
                            assert_eq!(Driven::Object(*o), of);
                            break;
                        }
                        k => panic!("{k:?}"),
                    };
                }
                if part.is_empty() { (0..shape.count()).collect() } else { part }
            };
            for x in &entry.sources {
                let (j, by, at) = match x {
                    Source::Item(i) => {
                        let i = &w.items[i.index()];
                        let j = label(i.process);
                        let at = places(&i.target.part, shape);
                        if let ItemKind::Latch { .. } = i.kind {
                            keeps[j].extend(at.iter().copied());
                        }
                        (j, By::Process, at)
                    }
                    Source::Process(p) => (label(*p), By::Refused, list[label(*p)].at.clone()),
                    Source::Block { region, connection } => {
                        let r = &d.unit.regions[region.index()];
                        let design::RegionKind::Block { connections, .. } = &r.kind else {
                            panic!("{}", shown());
                        };
                        let c = &connections[*connection as usize];
                        (source(r.label.as_ref().unwrap().as_str()), By::Block, actual(c))
                    }
                    Source::Instance { instance, connection } => {
                        let x = &d.unit.instances[instance.index()];
                        let c = &x.connections[*connection as usize];
                        assert_eq!(c.port, 1);
                        (source(x.label.as_str()), By::Instance, actual(c))
                    }
                    Source::External { .. } | Source::Unknown => panic!("{}", shown()),
                };
                assert_eq!(by, list[j].by, "{}", shown());
                has[j].extend(at);
            }
            for (l, h) in list.iter().zip(&mut has) {
                h.sort_unstable();
                assert_eq!(l.at, *h, "s{s}: {}", shown());
            }
            // How many values the function can be called with.
            let is_guarded = !kind.is_empty();
            let can_be_off = |j: usize, i: usize| {
                is_guarded && !keeps[j].contains(&i) && matches!(list[j].by, By::Process | By::Refused)
            };
            let mut counts = HashSet::new();
            for i in 0..shape.count() {
                let all: Vec<usize> = (0..list.len()).filter(|j| list[*j].at.contains(&i)).collect();
                let off = all.iter().filter(|j| can_be_off(**j, i)).count();
                // Without a source it has its default value.
                if !all.is_empty() {
                    counts.extend(all.len() - off..=all.len());
                }
            }
            // What a nested function asks for could be the index range, which the
            // text leaves open for no value and for one, and NATURAL has too many.
            let is_nested = matches!(fold.fixed, Some((_, _, 3))) && counts.iter().any(|n| *n == 1 || *n == 0 && *kind != " register");
            let is_right = shape == Shape::Logic
                || !is_nested && counts.iter().all(|n| fold.is_symmetric(*n, shape == Shape::Whole));
            let is_refused = |r: &Rule| match r {
                Rule::Refused(r) => {
                    let reason = w.refusals[r.index()].reason;
                    assert!(reason == Reason::Resolution || is_nested && reason == Reason::Limit);
                    true
                }
                _ => false,
            };
            assert_eq!(is_refused(&entry.resolution), !is_right, "s{s}: {}", shown());
            let what = if is_right { "given" } else { "refused" };
            *found.entry(format!("{shape:?} {what}")).or_default() += 1;
            if !is_right {
                continue;
            }
            // At the start each source has the default value.
            let mut value = vec![0; shape.count()];
            let highest = if shape == Shape::Logic { 9 } else { 3 };
            for cycle in 0..60 {
                for l in list.iter_mut() {
                    let is_off = cycle > 0
                        && is_guarded
                        && matches!(l.by, By::Process | By::Refused)
                        && rng.below(3) > 0;
                    l.now = (!is_off).then(|| {
                        let of = |_| if cycle == 0 { 0 } else { rng.below(highest) as i64 };
                        (0..shape.count()).map(of).collect()
                    });
                    if let Some(v) = &l.now {
                        l.last.clone_from(v);
                    }
                }
                // What the language gives, by the sources in any order.
                let mut order: Vec<usize> = (0..list.len()).collect();
                for i in (1..order.len()).rev() {
                    order.swap(i, rng.below(i + 1));
                }
                let mut expected = value.clone();
                for (i, v) in expected.iter_mut().enumerate() {
                    let on = order.iter().map(|j| &list[*j]).filter(|l| l.at.contains(&i));
                    let on: Vec<i64> = on.filter_map(|l| l.now.as_ref().map(|v| v[i])).collect();
                    if on.is_empty() {
                        *found.entry(format!("off{kind}")).or_default() += 1;
                        if *kind == " register" {
                            continue;
                        }
                    }
                    *v = match shape {
                        Shape::Logic => {
                            on.into_iter().reduce(|a, b| table(&RESOLVED, a, b)).unwrap_or(4)
                        }
                        _ => fold.of(&on.iter().map(|v| *v as usize).collect::<Vec<_>>(), shape == Shape::Whole) as i64,
                    };
                }
                // What a consumer of the table finds.
                let given: Vec<Vec<Option<i64>>> = (list.iter().enumerate())
                    .map(|(j, l)| {
                        let of = |i| match keeps[j].contains(&i) {
                            true => Some(l.last[i]),
                            false => l.now.as_ref().filter(|_| has[j].contains(&i)).map(|v| v[i]),
                        };
                        (0..shape.count()).map(of).collect()
                    })
                    .collect();
                let keeps_all = *kind == " register";
                let one = |r: &Rule, at: std::ops::Range<usize>| -> Vec<i64> {
                    match given.iter().all(|g| g[at.start].is_none()) && keeps_all {
                        true => value[at].to_vec(),
                        false => apply(r, at, &given).unwrap_or_else(|| panic!("s{s}: {given:?} {}", shown())),
                    }
                };
                let found: Vec<i64> = match &entry.resolution {
                    r @ (Rule::Function { .. } | Rule::Resolved) => one(r, 0..shape.count()),
                    r => {
                        let of = |i: usize| match r {
                            // It has no source.
                            _ if !list.iter().any(|l| l.at.contains(&i)) => value[i],
                            Rule::Elements(r) => one(r, i..i + 1)[0],
                            Rule::Fields(l) => one(&l[i], i..i + 1)[0],
                            r => panic!("{r:?}"),
                        };
                        (0..shape.count()).map(of).collect()
                    }
                };
                for i in 0..shape.count() {
                    if list.iter().any(|l| l.at.contains(&i)) {
                        assert_eq!(found[i], expected[i], "s{s} {i} in {cycle}: {given:?} {}", shown());
                    }
                }
                value = expected;
            }
        }
        found
    });
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for (k, n) in results.into_iter().flatten() {
        *found.entry(k).or_default() += n;
    }
    println!("{found:?}");
    for kind in ["Whole given", "Whole refused", "Array given", "Record given", "off bus", "off register"] {
        assert!(found.get(kind).is_some_and(|n| *n as u64 * 20 > count), "{kind}: {found:?}");
    }
}
