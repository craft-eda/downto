//! The results of the resolution functions of the user (WS-10, LRM 4.6,
//! 14.7.3.2).
//!
//! The text does not say in which order the sources stand in the array, so a
//! function whose result depends on it has none here. One that reads its inputs
//! in a loop is taken as a machine that goes from one value of its variables to
//! the next. Any other is evaluated for each choice of values, in each order.
use super::model::Merge;
use crate::base::{FastMap, FileId, Name};
use crate::db::{Db, Project, SourceFile};
use crate::design::{Design, SourceSpan, Value, evaluated, value};
use crate::eval::value::{Bounds, Dir};
use crate::eval::{self, Execution, Resolver, Sub};
use crate::hir::{DeclKind, Purity, SubprogramForm};
use crate::index::{UnitSource, file_units};
use crate::resolve::{Arena, DeclKey, decl_span, subprogram_body};
use crate::syntax::{SyntaxKind, SyntaxNode, SyntaxToken};
use crate::ty::decl_kind;
use std::cell::RefCell;
use std::rc::Rc;

/// What evaluation knows of a function.
struct Function<'a> {
    evaluator: Resolver<'a>,
    /// The range of the index subtype of its parameter.
    index: Bounds,
    form: Form,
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
    /// What the function does.
    Form(String),
}

/// The steps of a call of a function, apart from its inputs and operations.
pub(super) const CALL: u64 = 16;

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
            form: self.form(&key).unwrap_or_default(),
            evaluator,
        })
    }

    /// How the body of the function reads its parameter.
    fn form(&self, key: &DeclKey) -> Option<Form> {
        let (body, _) = subprogram_body(self.db, self.project, key)?;
        let range = decl_span(self.db, &body)?.range;
        let mut found = None;
        let mut next = Some(
            crate::db::parse(self.db, body.arena.unit().file)
                .tree
                .clone(),
        );
        while let Some(n) = next {
            next = n.child_containing(&range);
            if n.kind() == SyntaxKind::SubprogramBody {
                found = Some(n);
            }
        }
        form(&found?)
    }
}

/// How the text of a function reads its parameter.
#[derive(Clone, Copy, Default)]
struct Form {
    /// Only where an array without elements gives the same, whatever its index
    /// range is: by the attribute LENGTH, in the range of a loop, and before an
    /// index, which is an error then.
    is_same_for_none: bool,
    fold: Option<Fold>,
}

/// The parameter is read element by element in the iterations of one loop,
/// whose parameter has no other use.
#[derive(Clone, Copy)]
struct Fold {
    is_reversed: bool,
    /// Whether it is also asked if there is no element, or one.
    by_length: bool,
}

/// The [`Form`] of a body.
fn form(body: &SyntaxNode) -> Option<Form> {
    let tokens: Vec<SyntaxToken> = body.significant_tokens().collect();
    let is = |i: usize, text: &str| {
        let token = tokens.get(i);
        token.is_some_and(|t| t.text().eq_ignore_ascii_case(text))
    };
    let named = |i: usize, n: &Name| tokens.get(i).is_some_and(|t| Name::new(t.text()) == *n);
    // The first interface declaration: `( [constant] NAME : [in] ...`.
    let open = (0..tokens.len()).find(|i| is(*i, "("))?;
    let at = open + if is(open + 1, "constant") { 2 } else { 1 };
    let name = Name::new(tokens.get(at)?.text());
    if !is(at + 1, ":") {
        return Some(Form::default());
    }
    let attribute = |i: usize, list: &[&str]| is(i + 1, "'") && list.iter().any(|a| is(i + 2, a));
    let ends = ["left", "right", "low", "high"];
    // After a tick or dot another thing has the name.
    let uses = |n: &Name| -> Vec<usize> {
        let all = (at + 1..tokens.len()).filter(|i| named(*i, n));
        all.filter(|i| !is(i - 1, "'") && !is(i - 1, ".")).collect()
    };
    let list = uses(&name);
    let is_same_for_none = list.iter().all(|i| {
        let i = *i;
        attribute(i, &["length"])
            || is(i - 1, "in") && attribute(i, &["range", "reverse_range"])
            || is(i - 1, "(") && named(i - 2, &name) && attribute(i, &ends) && is(i + 3, ")")
            || is(i + 1, "(")
    });
    let fold = || {
        let range = |i: &&usize| is(**i - 1, "in") && attribute(**i, &["range", "reverse_range"]);
        let mut loops = list.iter().filter(range);
        let head = *loops.next()?;
        let parameter = Name::new(tokens.get(head - 2)?.text());
        let is_loop = is(head - 3, "for") && is(head + 3, "loop") && loops.next().is_none();
        // It stands in no other loop, and only a return leaves it.
        let opened = |i: &usize| is(*i, "loop") && !is(i - 1, "end");
        let closed = |i: &usize| is(*i, "loop") && is(i - 1, "end");
        let before = |f: &dyn Fn(&usize) -> bool| (1..head).filter(|i| f(i)).count();
        let is_free = before(&opened) == before(&closed);
        if !is_loop || !is_free || (0..tokens.len()).any(|i| is(i, "exit")) {
            return None;
        }
        let mut by_length = false;
        for i in &list {
            let i = *i;
            let element = is(i + 1, "(") && named(i + 2, &parameter) && is(i + 3, ")");
            // `NAME'length RELATION 0`, or 1.
            let asks = |i: usize| {
                attribute(i, &["length"])
                    && ["=", "/=", "<", "<=", ">", ">="]
                        .iter()
                        .any(|r| is(i + 3, r))
                    && (is(i + 4, "0") || is(i + 4, "1"))
                    && ["then", "and", "or", ")", ";"].iter().any(|n| is(i + 5, n))
            };
            // `NAME'length = 1 then return NAME ( NAME ' low )`, by the first
            // or the second of the names in the value.
            let alone = |i: usize| {
                is(i - 1, "return")
                    && is(i - 2, "then")
                    && i >= 7
                    && named(i - 7, &name)
                    && asks(i - 7)
                    && is(i - 4, "=")
                    && is(i - 3, "1")
                    && is(i + 1, "(")
                    && named(i + 2, &name)
                    && attribute(i + 2, &ends)
                    && is(i + 5, ")")
                    && is(i + 6, ";")
            };
            by_length |= asks(i);
            if i != head && !element && !asks(i) && !alone(i) && !alone(i - 2) {
                return None;
            }
        }
        // The parameter of the loop selects the element, and nothing else.
        let selects =
            |i: &usize| *i == head - 2 || is(i - 1, "(") && named(i - 2, &name) && is(i + 1, ")");
        uses(&parameter).iter().all(selects).then(|| Fold {
            is_reversed: attribute(head, &["reverse_range"]),
            by_length,
        })
    };
    Some(Form {
        is_same_for_none,
        fold: fold(),
    })
}

/// What the inputs of a fold leave.
#[derive(Clone, PartialEq, Eq, Hash)]
enum State {
    Start,
    /// The values of the variables after the last input, and with a single one
    /// the result if the function asks for the number.
    At(Vec<Value>, Option<Value>),
    /// It has returned this.
    Returned(Value, Option<Value>),
}

/// Some inputs of a fold, by their positions.
struct Node {
    inputs: Vec<u32>,
    value: Option<Value>,
    next: Vec<Option<u32>>,
}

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
        if counts.first() == Some(&0) && !self.form.is_same_for_none {
            return Err(Why::Form(
                "can depend on the index range of an array without elements, which the text \
                 leaves open (LRM 4.6, 14.7.3.2)"
                    .into(),
            ));
        }
        let mut steps = Steps { taken: 0, most };
        let folded = match self.form.fold {
            Some(form) if self.evaluator.has_one_loop() => {
                self.fold(form, &inputs, counts, &mut steps)?
            }
            _ => None,
        };
        let merges = match folded {
            Some(list) => list,
            None => self.each(&inputs, counts, &mut steps)?,
        };
        Ok(Table {
            merges,
            steps: steps.taken,
        })
    }

    /// Call the function with the inputs at the positions `list`.
    fn call(
        &mut self,
        range: Bounds,
        inputs: &[eval::Value],
        list: &[u32],
        steps: &mut Steps,
    ) -> Result<Option<Execution>, Why> {
        let of = |i: &u32| inputs[*i as usize].clone();
        let run = self.evaluator.call(range, list.iter().map(of).collect());
        let own = run.as_ref().map_or(0, |r| r.steps);
        steps.add(CALL + list.len() as u64 + own)?;
        Ok(run)
    }

    /// The table of a function that reads its inputs in one loop. What the
    /// iterations until then leave in its variables decides about the rest, so
    /// each value of these is looked at once. That any two inputs can be
    /// exchanged after each shows that no order matters. None if that is not
    /// shown.
    fn fold(
        &mut self,
        form: Fold,
        inputs: &[eval::Value],
        counts: &[u32],
        steps: &mut Steps,
    ) -> Result<Option<Vec<Merge>>, Why> {
        let last = counts.last().copied().unwrap_or(0) as usize;
        let form_of = |v: &eval::Value| value(v);
        let run = |me: &mut Self, list: &[u32], steps: &mut Steps| {
            let mut order = list.to_vec();
            if form.is_reversed {
                order.reverse();
            }
            let range = me.ranges(list.len() as u32)[0];
            let Some(run) = me.call(range, inputs, &order, steps)? else {
                return Ok(None);
            };
            let mut variables = Vec::new();
            for v in &run.variables {
                match v.iter().map(form_of).collect::<Option<Vec<_>>>() {
                    Some(v) => variables.push(v),
                    None => return Ok(None),
                }
            }
            Ok(value(&run.result).map(|v| (variables, v)))
        };
        let end = |variables: &[Vec<Value>], result: &Value, at: usize| match variables.get(at) {
            Some(v) => State::At(v.clone(), None),
            None => State::Returned(result.clone(), None),
        };
        let none = run(self, &[], steps)?;
        let first = match &none {
            Some((v, _)) if !form.by_length && !v.is_empty() => State::At(v[0].clone(), None),
            _ => State::Start,
        };
        let mut known: FastMap<State, u32> = FastMap::default();
        known.insert(first, 0);
        let mut nodes = vec![Node {
            inputs: Vec::new(),
            value: none.map(|n| n.1),
            next: Vec::new(),
        }];
        if counts.contains(&0) && nodes[0].value.is_none() {
            return Err(Why::Form(NO_RESULT.into()));
        }
        let mut at = 0;
        while at < nodes.len() {
            let before = nodes[at].inputs.clone();
            if before.len() == last {
                nodes[at].next = vec![None; inputs.len()];
                at += 1;
                continue;
            }
            for a in 0..inputs.len() as u32 {
                let mut list = before.clone();
                list.push(a);
                let count = list.len();
                let Some((mut variables, result)) = run(self, &list, steps)? else {
                    return match counts.contains(&(count as u32)) {
                        true => Err(Why::Form(NO_RESULT.into())),
                        false => Ok(None),
                    };
                };
                let mut state = if form.by_length && count == 1 {
                    // With more than one, the function goes another way.
                    let mut returned = result.clone();
                    if last > 1 {
                        list.push(0);
                        let Some(more) = run(self, &list, steps)? else {
                            return Ok(None);
                        };
                        list.pop();
                        (variables, returned) = more;
                    }
                    end(&variables, &returned, 1)
                } else {
                    end(&variables, &result, count)
                };
                if variables.is_empty() && last > 1 {
                    return Ok(None);
                }
                if form.by_length && count == 1 {
                    let (State::At(_, r) | State::Returned(_, r)) = &mut state else {
                        return Ok(None);
                    };
                    *r = Some(result.clone());
                }
                let next = *known.entry(state).or_insert_with(|| {
                    nodes.push(Node {
                        inputs: list,
                        value: Some(result.clone()),
                        next: Vec::new(),
                    });
                    nodes.len() as u32 - 1
                });
                if nodes[next as usize].value.as_ref() != Some(&result) {
                    return Ok(None);
                }
                nodes[at].next.push(Some(next));
            }
            at += 1;
        }
        let mut is_shown = true;
        for n in &nodes {
            let count = n.inputs.len() + 2;
            if count > last {
                continue;
            }
            steps.add((inputs.len() * inputs.len()) as u64)?;
            for a in 0..inputs.len() {
                for b in 0..a {
                    let way = |a: usize, b: usize| {
                        let next = nodes[n.next[a]? as usize].next[b]?;
                        Some(next)
                    };
                    let (one, two) = (way(a, b), way(b, a));
                    if one == two {
                        continue;
                    }
                    is_shown = false;
                    let result = |n: Option<u32>| n.map(|n| &nodes[n as usize].value);
                    if counts.contains(&(count as u32)) && result(one) != result(two) {
                        return Err(Why::Form(ORDER.into()));
                    }
                }
            }
        }
        let merge = |n: Node| Merge {
            value: n.value,
            next: n.next,
        };
        Ok(is_shown.then(|| nodes.into_iter().map(merge).collect()))
    }

    /// The table of any function, by a call for each order of each choice of
    /// inputs. It has an entry for each choice.
    fn each(
        &mut self,
        inputs: &[eval::Value],
        counts: &[u32],
        steps: &mut Steps,
    ) -> Result<Vec<Merge>, Why> {
        let last = counts.last().copied().unwrap_or(0) as usize;
        // Before anything that takes as long: at least a step for each call.
        let calls = |n: &u32| (inputs.len() as u64).saturating_pow(*n);
        let all = counts
            .iter()
            .map(calls)
            .fold(0u64, |a, b| a.saturating_add(b));
        if all.saturating_mul(CALL) > steps.most {
            return Err(Why::Limit);
        }
        let mut known: FastMap<Vec<u32>, u32> = FastMap::default();
        known.insert(Vec::new(), 0);
        let mut nodes = vec![Node {
            inputs: Vec::new(),
            value: None,
            next: Vec::new(),
        }];
        let mut at = 0;
        while at < nodes.len() {
            let before = nodes[at].inputs.clone();
            for a in 0..inputs.len() as u32 {
                let next = (before.len() < last).then(|| {
                    let mut list = before.clone();
                    list.insert(list.partition_point(|x| *x <= a), a);
                    *known.entry(list).or_insert_with_key(|list| {
                        nodes.push(Node {
                            inputs: list.clone(),
                            value: None,
                            next: Vec::new(),
                        });
                        nodes.len() as u32 - 1
                    })
                });
                nodes[at].next.push(next);
            }
            at += 1;
        }
        for count in counts {
            let ranges = self.ranges(*count);
            let mut digits = vec![0u32; *count as usize];
            loop {
                let mut result = None;
                for r in &ranges {
                    let run = self.call(*r, inputs, &digits, steps)?;
                    let Some(v) = run.as_ref().and_then(|r| value(&r.result)) else {
                        return Err(Why::Form(NO_RESULT.into()));
                    };
                    if result.as_ref().is_some_and(|old| *old != v) {
                        return Err(Why::Form(
                            "depends on the index value of a single source, which the text \
                             leaves open (LRM 14.7.3.2)"
                                .into(),
                        ));
                    }
                    result = Some(v);
                }
                let mut sorted = digits.clone();
                sorted.sort_unstable();
                let of = &mut nodes[known[&sorted] as usize].value;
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
        }
        let merge = |n: Node| Merge {
            value: n.value,
            next: n.next,
        };
        Ok(nodes.into_iter().map(merge).collect())
    }

    /// The index ranges to call the function with: that of a concatenation
    /// (LRM 9.2.5), and others where there is none.
    fn ranges(&self, count: u32) -> Vec<Bounds> {
        let Bounds { left, right, dir } = self.index;
        let one = |i, dir| Bounds::new(i, dir, i);
        match count {
            0 => vec![match dir {
                Dir::To => Bounds::new(1, dir, 0),
                Dir::Downto => Bounds::new(0, dir, 1),
            }],
            1 => vec![one(left, dir), one(right, dir), one(left, dir.reversed())],
            n => {
                let steps = i64::from(n) - 1;
                let right = match dir {
                    Dir::To => left + steps,
                    Dir::Downto => left - steps,
                };
                vec![Bounds::new(left, dir, right)]
            }
        }
    }
}
