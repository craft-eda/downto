//! The results of the resolution functions of the user (WS-10, LRM 4.6,
//! 14.7.3.2).
//!
//! The text does not say in which order the sources stand in the array, so a
//! function whose result depends on it has none here. It is evaluated for each
//! choice of values, in each order. Where that is too much, one whose lowered
//! body reads each input in an iteration of its own is evaluated for each value
//! that its variables can have after each iteration, which tells the same.
use super::model::Merge;
use crate::base::{FastMap, FileId};
use crate::db::{Db, Project, SourceFile};
use crate::design::{Design, SourceSpan, Value, evaluated, value};
use crate::eval::value::{Bounds, Dir};
use crate::eval::{self, Execution, Reads, Resolver, Sub};
use crate::hir::{DeclKind, Purity, SubprogramForm};
use crate::index::{UnitSource, file_units};
use crate::resolve::{Arena, DeclKey, decl_span};
use crate::ty::decl_kind;
use std::cell::RefCell;
use std::rc::Rc;

/// What evaluation knows of a function.
struct Function<'a> {
    evaluator: Resolver<'a>,
    /// The range of the index subtype of its parameter.
    index: Bounds,
    reads: Reads,
}

/// What a function gives for its inputs, as [`Rule::Function`] has it.
///
/// [`Rule::Function`]: super::model::Rule::Function
pub(super) struct Table {
    pub merges: Vec<Merge>,
    /// The steps that it took to find.
    pub steps: u64,
}

/// Why there is no table.
pub(super) enum Why {
    /// It takes too many steps.
    Limit,
    /// So does each index range of a single input.
    Ranges,
    /// What the function does.
    Form(String),
}

/// The steps of a call of a function, apart from its inputs and operations.
pub(super) const CALL: u64 = 16;

const RANGE: &str = "depends on the index value of a single source, which the text leaves open (LRM \
                     14.7.3.2)";

const ORDER: &str = "depends on the order of its sources, which the text leaves open (LRM 4.6, \
                     14.7.3.2)";

type Key = (SourceSpan, Vec<Value>, Vec<u32>);

/// The resolution functions of a design.
pub(super) struct Functions<'a> {
    db: &'a dyn Db,
    project: Project,
    design: &'a Design,
    files: RefCell<Option<FastMap<FileId, SourceFile>>>,
    /// By the place of the declaration.
    known: RefCell<FastMap<SourceSpan, Option<Function<'a>>>>,
    /// By the function, the values of an input and the numbers of inputs.
    tables: RefCell<FastMap<Key, Rc<Result<Table, Why>>>>,
    max_steps: u64,
}

impl<'a> Functions<'a> {
    pub fn new(db: &'a dyn Db, project: Project, design: &'a Design, max_steps: u64) -> Self {
        Self {
            db,
            project,
            design,
            files: RefCell::default(),
            known: RefCell::default(),
            tables: RefCell::default(),
            max_steps,
        }
    }

    /// Whether the composite inputs of the function declared at `at` take their
    /// index ranges from the sources.
    pub fn is_open(&self, at: SourceSpan) -> bool {
        self.with(at, |f| {
            f.evaluator
                .element()
                .any(|s| matches!(s, Sub::Array(a) if a.bounds.is_none()))
        })
        .unwrap_or(true)
    }

    /// What the function declared at `at` gives for each number of inputs in
    /// `counts`, in ascending order, that have one of `values` each.
    pub fn table(
        &self,
        at: SourceSpan,
        values: &[Value],
        counts: Vec<u32>,
    ) -> Rc<Result<Table, Why>> {
        let key = (at, values.to_vec(), counts);
        if let Some(t) = self.tables.borrow().get(&key) {
            return t.clone();
        }
        let t = self.with(at, |f| f.table(values, &key.2, self.max_steps));
        let t = Rc::new(t.unwrap_or_else(|| {
            let why = "is not evaluated, as one of an instance or with parts of an instance";
            Err(Why::Form(why.into()))
        }));
        self.tables.borrow_mut().insert(key, t.clone());
        t
    }

    fn with<T>(&self, at: SourceSpan, f: impl FnOnce(&mut Function<'a>) -> T) -> Option<T> {
        let mut known = self.known.borrow_mut();
        let of = known.entry(at).or_insert_with(|| self.function(at));
        of.as_mut().map(f)
    }

    fn function(&self, at: SourceSpan) -> Option<Function<'a>> {
        let (db, project) = (self.db, self.project);
        let mut files = self.files.borrow_mut();
        let files = files.get_or_insert_with(|| {
            let files = project.files(db);
            files.iter().map(|f| (f.id(db), *f)).collect()
        });
        let file = *files.get(&self.design.files[at.file as usize].id)?;
        let is_it = |k: &&DeclKey| {
            decl_span(db, k).is_some_and(|s| (s.range.start, s.range.end) == (at.start, at.end))
        };
        let key = file_units(db, file).units().iter().find_map(|u| {
            let unit = Arena::Unit(UnitSource { file, ast: u.ast });
            let (file, ast, body) = crate::infer::split(unit);
            let table = crate::resolve::table_query(db, file, ast, body);
            table.keys.iter().flatten().find(is_it).cloned()
        })?;
        let Some(DeclKind::Subprogram {
            function: true,
            purity,
            form,
            ..
        }) = decl_kind(db, &key)
        else {
            return None;
        };
        if purity == Some(Purity::Impure) || form == SubprogramForm::Instance {
            return None;
        }
        let evaluator = Resolver::new(db, project, key.clone())?;
        Some(Function {
            index: evaluator.index()?,
            reads: evaluator.reads(),
            evaluator,
        })
    }
}

/// What a function gives for one number of inputs, whatever their order is: a
/// machine with a layer of states for each number of inputs read. States that
/// give the same for all that can follow are one.
#[derive(PartialEq, Debug)]
struct Machine {
    /// For each state the one in the next layer that an input leads to.
    layers: Vec<Vec<Vec<u32>>>,
    /// Of the states of the last layer.
    results: Vec<Value>,
}

impl Machine {
    /// Join the states that give the same.
    fn reduce(mut layers: Vec<Vec<Vec<u32>>>, results: Vec<Value>) -> Self {
        /// The entries without repetition, and which of them each was.
        fn join<T: Clone + Eq + std::hash::Hash>(list: Vec<T>) -> (Vec<T>, Vec<u32>) {
            let mut known: FastMap<T, u32> = FastMap::default();
            let mut out = Vec::new();
            let of = list.into_iter().map(|x| {
                *known.entry(x).or_insert_with_key(|x| {
                    out.push(x.clone());
                    out.len() as u32 - 1
                })
            });
            let of = of.collect();
            (out, of)
        }
        let (results, mut of) = join(results);
        for layer in layers.iter_mut().rev() {
            for next in layer.iter_mut().flatten() {
                *next = of[*next as usize];
            }
            (*layer, of) = join(std::mem::take(layer));
        }
        Self { layers, results }
    }

    /// Whether any two inputs that follow each other can be exchanged. As no two
    /// states give the same, that is so if and only if no order matters.
    fn is_symmetric(&self) -> bool {
        self.layers.windows(2).all(|w| {
            w[0].iter().all(|next| {
                let way = |a: usize, b: usize| w[1][next[a] as usize][b];
                (0..next.len()).all(|a| (0..a).all(|b| way(a, b) == way(b, a)))
            })
        })
    }
}

/// What the inputs that are read leave.
#[derive(Clone, PartialEq, Eq, Hash)]
enum State {
    /// The values of the variables.
    At(Vec<Value>),
    /// It has returned this, or will whatever follows.
    Returned(Value),
}

/// What the iterations of a function do that is the same for each number of
/// inputs ([`Reads::is_even`]).
#[derive(Default)]
struct Walk {
    /// Each with the fewest inputs that lead there.
    states: Vec<(State, Vec<u32>)>,
    known: FastMap<State, u32>,
    /// What the function gives if no input follows, if that is static.
    results: Vec<Option<Value>>,
    /// The states that the inputs lead to; none before they are looked at.
    next: Vec<Vec<u32>>,
}

impl Walk {
    fn enter(&mut self, state: State, list: Vec<u32>, result: Option<Value>) -> u32 {
        if let Some(s) = self.known.get(&state) {
            // That of the first state is not known before.
            self.results[*s as usize] = result;
            return *s;
        }
        let new = self.states.len() as u32;
        self.known.insert(state.clone(), new);
        self.states.push((state, list));
        self.results.push(result);
        self.next.push(Vec::new());
        new
    }
}

/// The choices of inputs up to which each order of each is tried, also where the
/// body shows that fewer calls tell the same.
const EACH: u64 = 64;

/// The same where only a check of the two against each other asks for it.
const CHECKED: u64 = 1024;

/// The steps that a table takes.
struct Steps {
    taken: u64,
    most: u64,
}

impl Steps {
    fn add(&mut self, n: u64) -> Result<(), Why> {
        self.taken = self.taken.saturating_add(n);
        match self.taken <= self.most {
            true => Ok(()),
            false => Err(Why::Limit),
        }
    }
}

const NO_RESULT: &str = "has no static result for some of the values that its sources can have";

impl Function<'_> {
    fn table(&mut self, values: &[Value], counts: &[u32], most: u64) -> Result<Table, Why> {
        let last = counts.last().copied().unwrap_or(0);
        if u128::from(last) > self.index.len() {
            return Err(Why::Form(format!(
                "has a parameter whose index subtype has fewer values than there are sources, \
                 {last} (LRM 6.4.2.3)"
            )));
        }
        let element = self.evaluator.element();
        let inputs = values.iter().map(|v| evaluated(v, element));
        let Some(inputs) = inputs.collect::<Option<Vec<_>>>() else {
            let why = "does not take every value that a source can have";
            return Err(Why::Form(why.into()));
        };
        let mut steps = Steps { taken: 0, most };
        let mut machines = FastMap::default();
        let mut walk = Walk::default();
        for n in counts {
            machines.insert(*n, self.machine(&inputs, *n, &mut walk, &mut steps)?);
        }
        // With the results for the other numbers more entries are the same.
        // They are left out where there is none or it takes too long.
        for n in (0..=last).filter(|n| !counts.contains(n)) {
            let mut own = Steps {
                taken: steps.taken,
                most: most / 2,
            };
            match self.machine(&inputs, n, &mut walk, &mut own) {
                Ok(m) => {
                    machines.insert(n, m);
                }
                Err(Why::Limit) => break,
                Err(Why::Ranges | Why::Form(_)) => {}
            }
            steps.taken = own.taken;
        }
        Ok(Table {
            merges: merges(&machines, last, inputs.len(), &mut steps)?,
            steps: steps.taken,
        })
    }

    /// What it gives for `count` inputs, if no order of them and no index range
    /// that the text leaves open matters.
    fn machine(
        &mut self,
        inputs: &[eval::Value],
        count: u32,
        walk: &mut Walk,
        steps: &mut Steps,
    ) -> Result<Machine, Why> {
        let (ranges, is_all) = self.ranges(count, inputs.len(), steps)?;
        let choices = (inputs.len() as u64).saturating_pow(count);
        let fold = self.reads.fold.filter(|_| count > 1);
        if let Some(is_reversed) = fold
            && (choices > EACH || cfg!(debug_assertions))
        {
            let mut own = Steps {
                taken: steps.taken,
                most: steps.most,
            };
            let mut folded = Ok(None);
            if self.reads.is_even {
                folded = self.walk(is_reversed, walk, inputs, count, &mut own);
            }
            if matches!(folded, Ok(None)) {
                folded = self.fold(is_reversed, ranges[0], inputs, count, &mut own);
            }
            if let Ok(Some(m)) = &folded
                && choices <= CHECKED
                && cfg!(debug_assertions)
            {
                let mut free = Steps {
                    taken: 0,
                    most: u64::MAX,
                };
                let fold = self.fold(is_reversed, ranges[0], inputs, count, &mut free);
                let each = self.each(&ranges, inputs, count, &mut free);
                assert!(
                    [fold.ok().flatten(), each.ok()]
                        .iter()
                        .all(|x| x.as_ref() == Some(m)),
                    "a fold is not what each order gives"
                );
            }
            if choices > EACH
                && let Some(m) = folded?
            {
                *steps = own;
                return Ok(m);
            }
        }
        // Before anything that takes as long: at least a step for each call.
        let calls = choices.saturating_mul(ranges.len() as u64);
        if calls.saturating_mul(CALL) > steps.most {
            return Err(Why::Limit);
        }
        let machine = self.each(&ranges, inputs, count, steps)?;
        is_all.then_some(machine).ok_or(Why::Ranges)
    }

    /// Call the function with the inputs at the positions `list`.
    fn call(
        &mut self,
        range: Bounds,
        inputs: &[eval::Value],
        list: &[u32],
        steps: &mut Steps,
    ) -> Result<Execution, Why> {
        let of = |i: &u32| inputs[*i as usize].clone();
        let run = self.evaluator.call(range, list.iter().map(of).collect());
        let own = run.as_ref().map_or(0, |r| r.steps);
        steps.add(CALL + list.len() as u64 + own)?;
        run.ok_or_else(|| Why::Form(NO_RESULT.into()))
    }

    /// What a function gives that reads its inputs in one loop, each in an
    /// iteration of its own ([`Reads::fold`]). What the iterations until then
    /// leave in its variables decides about the rest, so each value of these is
    /// looked at once after each number of inputs. None if it does not come to
    /// the loop, or a variable has a value of another kind.
    fn fold(
        &mut self,
        is_reversed: bool,
        range: Bounds,
        inputs: &[eval::Value],
        count: u32,
        steps: &mut Steps,
    ) -> Result<Option<Machine>, Why> {
        let count = count as usize;
        let mut layers: Vec<Vec<Vec<u32>>> = Vec::new();
        // The states of a layer, each with some inputs that lead there.
        let mut now: Vec<(State, Vec<u32>)> = vec![(State::At(Vec::new()), Vec::new())];
        for at in 1..=count {
            let mut known: FastMap<State, u32> = FastMap::default();
            let mut next: Vec<(State, Vec<u32>)> = Vec::new();
            let mut layer = Vec::new();
            for (state, before) in &now {
                let mut row = Vec::new();
                for a in 0..inputs.len() as u32 {
                    let mut list = before.clone();
                    list.push(a);
                    let to = match state {
                        State::Returned(_) => state.clone(),
                        State::At(_) => {
                            let mut order = list.clone();
                            order.resize(count, 0);
                            if is_reversed {
                                order.reverse();
                            }
                            let run = self.call(range, inputs, &order, steps)?;
                            if run.variables.is_empty() || run.variables.len() > count + 1 {
                                return Ok(None);
                            }
                            match run.variables.get(at) {
                                Some(v) if at < count => {
                                    match v.iter().map(value).collect::<Option<Vec<_>>>() {
                                        Some(v) => State::At(v),
                                        None => return Ok(None),
                                    }
                                }
                                _ => match value(&run.result) {
                                    Some(v) => State::Returned(v),
                                    None => return Err(Why::Form(NO_RESULT.into())),
                                },
                            }
                        }
                    };
                    row.push(*known.entry(to).or_insert_with_key(|to| {
                        next.push((to.clone(), list));
                        next.len() as u32 - 1
                    }));
                }
                layer.push(row);
            }
            layers.push(layer);
            now = next;
        }
        let results = now.into_iter().filter_map(|(s, _)| match s {
            State::Returned(v) => Some(v),
            State::At(_) => None,
        });
        symmetric(layers, results.collect(), steps).map(Some)
    }

    /// The same for a function whose iterations do not depend on their number:
    /// what one does with a value is looked at once for each state, with no more
    /// inputs than lead there. None also if one of these calls has no result, as
    /// one with more inputs can still have one.
    fn walk(
        &mut self,
        is_reversed: bool,
        walk: &mut Walk,
        inputs: &[eval::Value],
        count: u32,
        steps: &mut Steps,
    ) -> Result<Option<Machine>, Why> {
        if walk.states.is_empty() {
            walk.enter(State::At(Vec::new()), Vec::new(), None);
        }
        let mut layers: Vec<Vec<Vec<u32>>> = Vec::new();
        let mut now = vec![0];
        for _ in 0..count {
            let mut known: FastMap<u32, u32> = FastMap::default();
            let mut next = Vec::new();
            let mut layer = Vec::new();
            for s in &now {
                if walk.next[*s as usize].is_empty() {
                    let Some(all) = self.follow(is_reversed, walk, *s, inputs, steps)? else {
                        return Ok(None);
                    };
                    walk.next[*s as usize] = all;
                }
                let row = walk.next[*s as usize].iter().map(|to| {
                    *known.entry(*to).or_insert_with(|| {
                        next.push(*to);
                        next.len() as u32 - 1
                    })
                });
                layer.push(row.collect());
            }
            steps.add((now.len() * inputs.len()) as u64)?;
            layers.push(layer);
            now = next;
        }
        let results = now.iter().map(|s| walk.results[*s as usize].clone());
        match results.collect::<Option<Vec<_>>>() {
            Some(results) => symmetric(layers, results, steps).map(Some),
            None => Err(Why::Form(NO_RESULT.into())),
        }
    }

    /// The states that the inputs lead to from the state `s`.
    fn follow(
        &mut self,
        is_reversed: bool,
        walk: &mut Walk,
        s: u32,
        inputs: &[eval::Value],
        steps: &mut Steps,
    ) -> Result<Option<Vec<u32>>, Why> {
        let (state, before) = walk.states[s as usize].clone();
        if let State::Returned(_) = state {
            return Ok(Some(vec![s; inputs.len()]));
        }
        let count = before.len() as u32 + 1;
        let (ranges, _) = self.ranges(count, inputs.len(), steps)?;
        let mut out = Vec::new();
        for a in 0..inputs.len() as u32 {
            let mut list = before.clone();
            list.push(a);
            let mut order = list.clone();
            if is_reversed {
                order.reverse();
            }
            let run = match self.call(ranges[0], inputs, &order, steps) {
                Ok(run) => run,
                Err(Why::Limit) => return Err(Why::Limit),
                Err(_) => return Ok(None),
            };
            let result = value(&run.result);
            let ends = run.variables.len();
            let to = if ends == list.len() + 1 {
                let v = run.variables[list.len()].iter().map(value);
                v.collect::<Option<Vec<_>>>().map(State::At)
            } else if ends == list.len() {
                result.clone().map(State::Returned)
            } else {
                None
            };
            let Some(to) = to else {
                return Ok(None);
            };
            out.push(walk.enter(to, list, result));
        }
        Ok(Some(out))
    }

    /// What any function gives, by a call for each order of each choice of
    /// inputs and each index range.
    fn each(
        &mut self,
        ranges: &[Bounds],
        inputs: &[eval::Value],
        count: u32,
        steps: &mut Steps,
    ) -> Result<Machine, Why> {
        // The choices whatever their order, by their number of inputs.
        let mut layers = Vec::new();
        let mut now: Vec<Vec<u32>> = vec![Vec::new()];
        let mut known: FastMap<Vec<u32>, u32> = FastMap::default();
        known.insert(Vec::new(), 0);
        for _ in 0..count {
            known.clear();
            let mut next = Vec::new();
            let mut layer = Vec::new();
            for before in &now {
                let row = (0..inputs.len() as u32).map(|a| {
                    let mut list = before.clone();
                    list.insert(list.partition_point(|x| *x <= a), a);
                    *known.entry(list).or_insert_with_key(|list| {
                        next.push(list.clone());
                        next.len() as u32 - 1
                    })
                });
                layer.push(row.collect());
            }
            layers.push(layer);
            now = next;
        }
        let mut results: Vec<Option<Value>> = vec![None; now.len()];
        let mut digits = vec![0u32; count as usize];
        loop {
            let mut result = None;
            for r in ranges {
                let run = self.call(*r, inputs, &digits, steps)?;
                let Some(v) = value(&run.result) else {
                    return Err(Why::Form(NO_RESULT.into()));
                };
                if result.as_ref().is_some_and(|old| *old != v) {
                    return Err(Why::Form(RANGE.into()));
                }
                result = Some(v);
            }
            let mut sorted = digits.clone();
            sorted.sort_unstable();
            let of = &mut results[known[&sorted] as usize];
            if of.is_some() && *of != result {
                return Err(Why::Form(ORDER.into()));
            }
            *of = result;
            // The next choice.
            let more = |d: &u32| (*d as usize) + 1 < inputs.len();
            let Some(at) = digits.iter().rposition(more) else {
                break;
            };
            digits[at] += 1;
            digits[at + 1..].fill(0);
        }
        Ok(Machine::reduce(
            layers,
            results.into_iter().flatten().collect(),
        ))
    }

    /// The index ranges to call the function with, and whether they stand for all
    /// that there can be. That of a concatenation is stated (LRM 9.2.5). A single
    /// value and none are no concatenation, so any range can be theirs, and one
    /// stands for all only if the body asks for nothing that depends on it.
    fn ranges(&self, count: u32, inputs: usize, steps: &Steps) -> Result<(Vec<Bounds>, bool), Why> {
        let Bounds { left, right, dir } = self.index;
        let one = |i, dir| Bounds::new(i, dir, i);
        let ranges = match count {
            0 if self.reads.is_free => vec![match dir {
                Dir::To => Bounds::new(1, dir, 0),
                Dir::Downto => Bounds::new(0, dir, 1),
            }],
            // The bounds of a null range need not belong to the subtype.
            0 => {
                return Err(Why::Form(
                    "can depend on the index range of an array without elements, which the text \
                     leaves open (LRM 4.6, 14.7.3.2)"
                        .into(),
                ));
            }
            1 if self.reads.is_free => vec![one(left, dir)],
            1 => {
                let calls = self.index.len().saturating_mul(2 * inputs as u128);
                if calls.saturating_mul(u128::from(CALL)) > u128::from(steps.most) {
                    // These can only show that the result does depend on it.
                    let some = vec![one(left, dir), one(right, dir), one(left, dir.reversed())];
                    return Ok((some, false));
                }
                let all = left.min(right)..=left.max(right);
                all.flat_map(|i| [one(i, dir), one(i, dir.reversed())])
                    .collect()
            }
            n => {
                let steps = i64::from(n) - 1;
                let right = match dir {
                    Dir::To => left + steps,
                    Dir::Downto => left - steps,
                };
                vec![Bounds::new(left, dir, right)]
            }
        };
        Ok((ranges, true))
    }
}

/// The machine of these states, if no order of the inputs matters.
fn symmetric(
    layers: Vec<Vec<Vec<u32>>>,
    results: Vec<Value>,
    steps: &mut Steps,
) -> Result<Machine, Why> {
    let machine = Machine::reduce(layers, results);
    // The pairs of inputs of each state.
    let pairs = machine
        .layers
        .iter()
        .flatten()
        .map(|next| next.len() * next.len() / 2);
    steps.add(pairs.sum::<usize>() as u64)?;
    match machine.is_symmetric() {
        true => Ok(machine),
        false => Err(Why::Form(ORDER.into())),
    }
}

/// The entries that stand for all `machines`, by their numbers of inputs, with
/// one for each of the numbers up to `last`. Entries that give the same for all
/// inputs that can still follow are one.
fn merges(
    machines: &FastMap<u32, Machine>,
    last: u32,
    inputs: usize,
    steps: &mut Steps,
) -> Result<Vec<Merge>, Why> {
    struct Node {
        count: u32,
        /// The state of each machine for no fewer inputs, in order.
        states: Vec<u32>,
        value: Option<u32>,
        next: Vec<u32>,
    }
    let mut order: Vec<u32> = machines.keys().copied().collect();
    order.sort_unstable();
    let from = |count: u32| &order[order.partition_point(|n| *n < count)..];
    let mut values: Vec<&Value> = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut known: FastMap<(u32, Vec<u32>), u32> = FastMap::default();
    let mut add = |nodes: &mut Vec<Node>, count: u32, states: Vec<u32>| {
        *known
            .entry((count, states))
            .or_insert_with_key(|(_, states)| {
                let value = machines.get(&count).map(|m| {
                    // The machine for the least number stands first.
                    let v = &m.results[states[0] as usize];
                    values.iter().position(|x| *x == v).unwrap_or_else(|| {
                        values.push(v);
                        values.len() - 1
                    }) as u32
                });
                nodes.push(Node {
                    count,
                    states: states.clone(),
                    value,
                    next: Vec::new(),
                });
                nodes.len() as u32 - 1
            })
    };
    add(&mut nodes, 0, vec![0; order.len()]);
    let mut at = 0;
    while at < nodes.len() {
        let count = nodes[at].count;
        steps.add(inputs as u64 * u64::from(last - count + 1))?;
        if count < last {
            let skip = from(count).len() - from(count + 1).len();
            let states: Vec<Vec<u32>> = (0..inputs)
                .map(|a| {
                    let of = from(count + 1).iter().zip(&nodes[at].states[skip..]);
                    of.map(|(n, s)| machines[n].layers[count as usize][*s as usize][a])
                        .collect()
                })
                .collect();
            for states in states {
                let next = add(&mut nodes, count + 1, states);
                nodes[at].next.push(next);
            }
        }
        at += 1;
    }
    // What a node gives for up to `more` further inputs, as a number.
    let mut kinds: Vec<Vec<u32>> = vec![Vec::new(); nodes.len()];
    for more in 0..=last {
        let mut known: FastMap<(Option<u32>, Vec<u32>), u32> = FastMap::default();
        for i in 0..nodes.len() {
            let n = &nodes[i];
            if n.count + more > last {
                continue;
            }
            let next = n.next.iter().filter(|_| more > 0);
            let next = next.map(|x| kinds[*x as usize][more as usize - 1]);
            let key = (n.value, next.collect());
            let new = known.len() as u32;
            let kind = *known.entry(key).or_insert(new);
            kinds[i].push(kind);
        }
    }
    // An entry stands for each node that gives the same as far as that goes. It
    // was found before, so it goes no less far.
    let mut entries: Vec<u32> = Vec::new();
    let mut same: FastMap<(u32, u32), u32> = FastMap::default();
    let mut enter = |entries: &mut Vec<u32>, node: u32| {
        let kinds = &kinds[node as usize];
        let all = (kinds.len() as u32 - 1, kinds[kinds.len() - 1]);
        if same.contains_key(&all) {
            return;
        }
        for (more, kind) in kinds.iter().enumerate() {
            let new = entries.len() as u32;
            same.entry((more as u32, *kind)).or_insert(new);
        }
        entries.push(node);
    };
    enter(&mut entries, 0);
    let mut out: Vec<Merge> = Vec::new();
    let mut at = 0;
    while at < entries.len() {
        let node = entries[at] as usize;
        nodes[node]
            .next
            .iter()
            .for_each(|x| enter(&mut entries, *x));
        at += 1;
    }
    for e in &entries {
        let n = &nodes[*e as usize];
        let next = n.next.iter().map(|x| {
            let more = last - nodes[*x as usize].count;
            Some(same[&(more, kinds[*x as usize][more as usize])])
        });
        let mut next: Vec<Option<u32>> = next.collect();
        next.resize(inputs, None);
        out.push(Merge {
            value: n.value.map(|v| values[v as usize].clone()),
            next,
        });
    }
    Ok(out)
}
