//! Generated processes with assignments to slices whose bounds are not static,
//! and a model of their executions (WS-8).
//!
//! The model knows the index values of a slice in an execution and gives each of
//! them its element, from the left (LRM 8.5, 10.5.2.2, 10.6.2.2). An execution in
//! which one is not an index value of the prefix is an error and has no result.
use super::*;

/// A value of the type `integer` in the source: `factor * name + offset`.
#[derive(Clone, Copy)]
struct Term {
    /// The input that it has, which is one of 0 to 3.
    name: usize,
    factor: i64,
    offset: i64,
}

const NAMES: [&str; 2] = ["n", "m"];

impl Term {
    fn value(&self, inputs: &[i64; 2]) -> i64 {
        self.factor * inputs[self.name] + self.offset
    }

    /// Its text, in one of some forms with the same value.
    fn text(&self, rng: &mut Rng) -> String {
        let n = NAMES[self.name];
        let (f, o) = (self.factor, self.offset);
        match (f, rng.below(3)) {
            (1, 0) => format!("{} + ({n} - 1)", o + 1),
            (1, _) => format!("{n} + ({o})"),
            (-1, _) => format!("{o} - {n}"),
            (_, 0) if o >= f => format!("({n} + {}) * {f} + {}", o / f, o % f),
            _ => format!("{f} * {n} + ({o})"),
        }
    }

    /// The same value, which the stage does not know to be it.
    fn other(&self) -> String {
        format!("({} mod 8) * ({}) + ({})", NAMES[self.name], self.factor, self.offset)
    }

    fn plus(self, n: i64) -> Self {
        let offset = self.offset + n;
        Self { offset, ..self }
    }
}

/// An array of bits with the name `name`.
#[derive(Clone, Copy)]
struct Array {
    name: &'static str,
    low: i64,
    high: i64,
    is_up: bool,
}

/// A slice of the array `of` with the lowest index value `low`.
#[derive(Clone, Copy)]
struct Place {
    of: usize,
    low: Term,
    len: i64,
}

enum Data {
    Slice(Place),
    Not(Place),
    /// An aggregate with the bits `c` and `d` by position.
    Bits(Vec<bool>),
    /// The same by name: with the lowest choice as its left one or right one, as
    /// the target has it.
    Named(Vec<bool>),
    /// `(others => c)`.
    All,
}

enum St {
    Assign(Place, Data),
    /// With the bit that is the condition.
    If(bool, Vec<St>, Vec<St>),
}

/// The signal, the variable and the input.
const ARRAYS: usize = 3;

struct Process {
    arrays: [Array; ARRAYS],
    body: Vec<St>,
    text: String,
}

impl Array {
    fn mark(&self) -> String {
        let (l, r) = (self.low, self.high);
        match self.is_up {
            true => format!("bit_vector({l} to {r})"),
            false => format!("bit_vector({r} downto {l})"),
        }
    }

    /// The place of the index value `i` from the left.
    fn place(&self, i: i64) -> Option<usize> {
        (self.low..=self.high).contains(&i).then_some(match self.is_up {
            true => i - self.low,
            false => self.high - i,
        } as usize)
    }
}

impl Place {
    /// Of an array in which most executions have it.
    fn any(of: usize, a: &Array, len: i64, rng: &mut Rng) -> Self {
        let factor = [1, 1, 2, -1][rng.below(4)];
        let least = a.low - 3 * factor.min(0);
        let most = (a.high - len + 1 - 3 * factor.max(0)).max(least);
        // One in some goes one too far.
        let more = usize::from(rng.below(6) == 0);
        let offset = least + rng.below((most - least + 1) as usize + more) as i64;
        let name = rng.below(2);
        Self { of, low: Term { name, factor, offset }, len }
    }

    fn text(&self, arrays: &[Array; ARRAYS], is_known: bool, rng: &mut Rng) -> String {
        let a = &arrays[self.of];
        let low = self.low.text(rng);
        let high = self.low.plus(self.len - 1);
        let high = if is_known { high.text(rng) } else { high.other() };
        match a.is_up {
            true => format!("{}({low} to {high})", a.name),
            false => format!("{}({high} downto {low})", a.name),
        }
    }

    /// The places of its elements from the left.
    fn places(&self, arrays: &[Array; ARRAYS], inputs: &[i64; 2]) -> Option<Vec<usize>> {
        let a = &arrays[self.of];
        let low = self.low.value(inputs);
        let mut list: Vec<i64> = (low..low + self.len).collect();
        if !a.is_up {
            list.reverse();
        }
        list.into_iter().map(|i| a.place(i)).collect()
    }
}

fn statements(
    arrays: &[Array; ARRAYS],
    count: usize,
    depth: usize,
    rng: &mut Rng,
    text: &mut String,
) -> Vec<St> {
    let mut out = Vec::new();
    for _ in 0..count {
        if depth > 0 && rng.below(4) == 0 {
            let of = rng.below(2) == 0;
            let _ = writeln!(text, "if {} = '1' then", if of { "c" } else { "d" });
            let a = statements(arrays, 1, depth - 1, rng, text);
            text.push_str("else\n");
            let b = statements(arrays, 1, depth - 1, rng, text);
            text.push_str("end if;\n");
            out.push(St::If(of, a, b));
            continue;
        }
        let to = rng.below(2);
        let len = rng.below(4) as i64 + usize::from(rng.below(8) > 0) as i64;
        let target = Place::any(to, &arrays[to], len, rng);
        let bit = |b: &bool| if *b { "c" } else { "d" };
        let mut is_known = rng.below(2) == 0;
        let bits = |rng: &mut Rng| (0..len).map(|_| rng.below(2) == 0).collect::<Vec<_>>();
        let (data, shown) = match rng.below(6) {
            0 if len > 1 => {
                let list = bits(rng);
                let shown = list.iter().map(bit).collect::<Vec<_>>().join(", ");
                (Data::Bits(list), format!("({shown})"))
            }
            1 if len > 1 => {
                let list = bits(rng);
                let first = rng.below(4);
                let shown: Vec<String> = (list.iter().enumerate())
                    .map(|(i, b)| format!("{} => {}", first + i, bit(b)))
                    .collect();
                (Data::Named(list), format!("({})", shown.join(", ")))
            }
            2 => {
                is_known = true;
                (Data::All, "(others => c)".to_owned())
            }
            k => {
                let of = 1 + rng.below(2);
                let from = Place::any(of, &arrays[of], len, rng);
                // One of the two has to tell.
                let tells = is_known || rng.below(2) == 0;
                is_known |= !tells;
                let shown = from.text(arrays, tells, rng);
                match k {
                    3 => {
                        // The result of an operation has no length that is known.
                        is_known = true;
                        (Data::Not(from), format!("not {shown}"))
                    }
                    _ => (Data::Slice(from), shown),
                }
            }
        };
        let word = if to == 0 { "<=" } else { ":=" };
        let _ = writeln!(text, "{} {word} {shown};", target.text(arrays, is_known, rng));
        out.push(St::Assign(target, data));
    }
    out
}

fn process(rng: &mut Rng) -> Process {
    let arrays = [("q", 9), ("v", 9), ("x", 15)].map(|(name, size)| {
        let low = rng.below(4) as i64;
        Array { name, low, high: low + size, is_up: rng.below(2) == 0 }
    });
    let mut text = String::new();
    let count = 2 + rng.below(4);
    let body = statements(&arrays, count, 2, rng, &mut text);
    Process { arrays, body, text }
}

/// The values of the arrays after the statements. None is an error.
fn run(p: &Process, body: &[St], at: &mut [Vec<i64>; ARRAYS], inputs: &[i64; 2], bits: [i64; 2]) -> Option<()> {
    let bit = |b: &bool| bits[usize::from(!*b)];
    for s in body {
        match s {
            St::If(of, a, b) => run(p, if bit(of) == 1 { a } else { b }, at, inputs, bits)?,
            St::Assign(to, data) => {
                let places = to.places(&p.arrays, inputs)?;
                let read = |from: &Place| {
                    let places = from.places(&p.arrays, inputs)?;
                    Some(places.iter().map(|i| at[from.of][*i]).collect::<Vec<_>>())
                };
                let values = match data {
                    Data::Slice(from) => read(from)?,
                    Data::Not(from) => read(from)?.iter().map(|b| 1 - b).collect(),
                    Data::Bits(list) => list.iter().map(bit).collect(),
                    Data::Named(list) => {
                        let mut list: Vec<i64> = list.iter().map(bit).collect();
                        if !p.arrays[to.of].is_up {
                            list.reverse();
                        }
                        list
                    }
                    Data::All => vec![bits[0]; places.len()],
                };
                assert_eq!(values.len(), places.len());
                for (i, v) in places.into_iter().zip(values) {
                    at[to.of][i] = v;
                }
            }
        }
    }
    Some(())
}

/// The items give each element what the statements do, from all values that the
/// bounds can have, as a combinational process, a latch and a register. Those of
/// an execution with an error are not looked at. `WORD_SEED` and
/// `WORD_PROCESSES` run others.
#[test]
fn slices_get_what_their_statements_give() {
    let count = number("WORD_PROCESSES", if cfg!(debug_assertions) { 60 } else { 1_000 });
    let seed = number("WORD_SEED", 0x5EED_0000_1076_0435);
    let inputs: Vec<u64> = (0..count).collect();
    let results = pool::map(&inputs, |i| format!("process {i}"), Reused::new, |r, n| {
        let mut rng = Rng(seed.wrapping_add(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        let p = process(&mut rng);
        let [q, v, x] = &p.arrays;
        let mut text = format!(
            "entity top is port (k, c, d : in bit; n, m : in natural range 0 to 3; x : in {}); end;\n\
             architecture rtl of top is begin\n",
            x.mark()
        );
        let heads = ["q <= (others => '0');\n", "if k = '1' then\n", "if k'event and k = '1' then\n"];
        for (i, head) in heads.iter().enumerate() {
            let end = if i > 0 { "end if;\n" } else { "" };
            let _ = write!(
                text,
                "b{i} : block signal q : {}; signal o : {}; begin process (all) variable v : {}; begin\n\
                 {head}v := (others => '1');\n{}o <= v;\n{end}end process; end block;\n",
                q.mark(), v.mark(), v.mark(), p.text
            );
        }
        text.push_str("end;\n");
        let s = r.load(&[("t.vhd", "work", &text)]);
        let report = s.word(&ElabRequest::new("work", "top"), WordLimits::default()).unwrap();
        check_report(&report);
        let shown = || format!("{text}\n{}", dump::word(&report));
        let (d, w) = (&report.design.units[0], &report.units[0]);
        assert!(w.refusals.is_empty(), "{}", shown());
        let id = |name: &str| {
            let at = d.unit.objects.iter().position(|o| o.name.as_str() == name).unwrap();
            ObjectId(at as u32)
        };
        let (mut compared, mut errors) = (0, 0);
        for (n, m) in (0..4).flat_map(|n| (0..4).map(move |m| (n, m))) {
            let bits = [rng.below(2) as i64, rng.below(2) as i64];
            let mut random = |a: &Array| (a.low..=a.high).map(|_| rng.below(2) as i64).collect::<Vec<_>>();
            let (before, input) = (random(q), random(x));
            let signals = HashMap::from([
                (id("k"), V::Int(1)),
                (id("c"), V::Int(bits[0])),
                (id("d"), V::Int(bits[1])),
                (id("n"), V::Int(n)),
                (id("m"), V::Int(m)),
                (id("x"), from_ints(input.iter().copied())),
            ]);
            for (i, process) in w.processes.iter().enumerate() {
                let Outcome::Items(items) = &process.outcome else {
                    unreachable!("nothing is refused");
                };
                let start = if i == 0 { vec![0; before.len()] } else { before.clone() };
                let mut at = [start, vec![1; (v.high - v.low + 1) as usize], input.clone()];
                if run(&p, &p.body, &mut at, &[n, m], bits).is_none() {
                    errors += 1;
                    continue;
                }
                for item in items.iter().map(|i| &w.items[i.index()]) {
                    let Driven::Object(o) = item.target.of else {
                        panic!("{}", shown());
                    };
                    let is_q = d.unit.objects[o.index()].name.as_str() == "q";
                    let of = Eval {
                        d,
                        w,
                        signals: &signals,
                        known: RefCell::default(),
                        hold: is_q.then(|| from_ints(before.iter().copied())),
                        states: &[],
                    };
                    let data = match &item.kind {
                        ItemKind::Assign { data } => *data,
                        ItemKind::Latch { enable, data, .. } => {
                            let enable = of.expr(*enable);
                            if enable.unwrap_or_else(|| panic!("an error: {}", shown())).int() == 0 {
                                assert!(is_q && at[0] == before, "no write: {}", shown());
                                continue;
                            }
                            *data
                        }
                        ItemKind::Register { clocks, .. } => clocks[0].data,
                        k => panic!("{k:?}"),
                    };
                    assert!(item.target.part.is_empty(), "the longest static prefix is the whole");
                    let value = of.expr(data).unwrap_or_else(|| panic!("an error: {}", shown()));
                    let expected = &at[usize::from(!is_q)];
                    assert_eq!(value.ints(), *expected, "n = {n}, m = {m}, {bits:?}: {}", shown());
                    compared += 1;
                }
            }
        }
        (compared, errors)
    });
    let compared: usize = results.iter().map(|r| r.0).sum();
    let errors: usize = results.iter().map(|r| r.1).sum();
    println!("{compared} values of items compared, {errors} executions with an error");
    assert!(compared > 20 * errors.max(count as usize), "{compared} values, {errors} errors");
    assert!(errors > 0);
}

/// Statements that share a long sum as the bound of a slice do not walk it each
/// (WS-15): the distance of two bounds is known if they are one value behind few
/// operations.
#[test]
fn bounds_of_slices_take_linear_work() {
    let n = if cfg!(debug_assertions) { 200 } else { 2_000 };
    let report = |body: String| {
        let text = format!(
            "entity top is port (a : in natural; x : in bit_vector(1 downto 0); q : out bit_vector(15 downto 0)); \
             end;\narchitecture rtl of top is begin\nprocess (all) variable i : integer; begin\n\
             i := a;\nq <= (others => '0');\n{body}end process;\nend;\n"
        );
        let report = words(&text);
        check_report(&report);
        report
    };
    let entries = |n: usize| {
        let line = |k| format!("i := i + {};\nq(i + 1 downto i) <= x;\nq(i downto 0) <= x;\n", k % 2);
        let report = report((0..n).map(line).collect());
        let w = &report.units[0];
        assert_eq!(w.items.len(), 1, "{:?}", report.diagnostics.last());
        w.exprs.len() + dump::word(&report).len() / 40
    };
    let (a, b) = (entries(n), entries(4 * n));
    assert!(a > 5 * n && b < 5 * a, "{a} entries and {b}");
    let refusals = |n: usize| {
        let slice = format!("(i downto a + {})", n - 1);
        let report = report("i := i + 1;\n".repeat(n) + &format!("q{slice} <= x{slice};\n"));
        let list = report.units[0].refusals.iter();
        list.map(|r| r.message.clone()).collect::<Vec<_>>()
    };
    assert_eq!(refusals(100), Vec::<String>::new());
    let message = "an assignment to a slice with a number of elements that is not known";
    assert!(matches!(refusals(1_000).as_slice(), [m] if m.starts_with(message)));
}
