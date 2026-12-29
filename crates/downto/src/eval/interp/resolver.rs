//! Calls of a resolution function with values that the caller chooses (LRM
//! 1076-2008 4.6). Evaluation is static, so a function that needs a generic, a
//! signal or an effect gives no value.
use super::*;
use crate::base::FastSet;
use crate::db::{Db, Project};
use crate::eval::subtype::ArraySub;
use crate::hir::{Assoc, DeclKind, Expr};

/// A function of one array parameter.
pub(crate) struct Resolver<'a> {
    ev: Ev<'a>,
    key: DeclKey,
    callee: Lowered,
    link: Link,
    parameter: Arc<ArraySub>,
}

impl<'a> Resolver<'a> {
    /// None if the body of `key` is not evaluated, or is of another form.
    pub fn new(db: &'a dyn Db, project: Project, key: DeclKey) -> Option<Self> {
        // From where the body is, every part that it uses is elaborated.
        let (at, _) = crate::resolve::subprogram_body(db, project, &key)?;
        let mut ev = Ev::lazy(db, project, at.arena);
        let (body, link) = ev.callee_body(ExprId(0), &key).ok()?;
        let callee = ev.body(body);
        let outer = std::mem::replace(&mut ev.inst.cur, link.bscope);
        let formals = ev.formals(&callee.0);
        ev.inst.cur = outer;
        let parameter = match formals.ok()?.params.as_slice() {
            [Sub::Array(a)] if a.bounds.is_none() && a.index.len() == 1 => a.clone(),
            _ => return None,
        };
        Some(Self {
            ev,
            key,
            callee,
            link,
            parameter,
        })
    }

    /// The subtype of the elements of the parameter.
    pub fn element(&self) -> &Sub {
        &self.parameter.element
    }

    /// The range of its index subtype.
    pub fn index(&self) -> Option<Bounds> {
        self.parameter.index[0].range.bounds()
    }

    /// How the body reads its parameter, from its expressions and what their
    /// names denote. Whatever is not of a form that is known to be harmless
    /// answers no.
    pub fn reads(&self) -> Reads {
        let (ir, names, _) = &self.callee;
        let Arena::Body(id) = ir.arena else {
            return Reads::default();
        };
        let body = crate::hir::body(self.ev.db, id);
        let expr = |e: ExprId| &body.exprs[e.0 as usize];
        let slot = |e: ExprId| names.get(e.0 as usize).copied().unwrap_or(u32::MAX);
        let is_name = |e: ExprId| matches!(expr(e), Expr::Name(_) | Expr::Selected { .. });
        let is_parameter = |e: ExprId| is_name(e) && slot(e) == 0;
        // The attribute of the parameter that an expression is.
        let attribute = |e: ExprId| match expr(e) {
            Expr::Attribute {
                prefix,
                signature: None,
                designator: Some(d),
            } if is_parameter(*prefix) => Some((*prefix, d.as_str())),
            _ => None,
        };
        // What another body or an alias would read is not seen here.
        let is_plain = body.locals.decls.iter().all(|d| {
            matches!(
                d.kind,
                DeclKind::Constant { .. }
                    | DeclKind::Variable { shared: false }
                    | DeclKind::Subtype
                    | DeclKind::LoopParameter
                    | DeclKind::Label(_)
            )
        });
        if !is_plain {
            return Reads::default();
        }
        let mut loops: Vec<(usize, u32, ExprId)> = Vec::new();
        let mut goes_back = false;
        for (pc, op) in ir.code.iter().enumerate() {
            let is_back = |to: &u32| *to as usize <= pc;
            match op {
                Op::ForStart { slot, range, .. } => loops.push((pc, *slot, *range)),
                Op::Jump(to) | Op::Branch { to, .. } | Op::Short { to, .. } => {
                    goes_back |= is_back(to);
                }
                _ => {}
            }
        }
        // The uses of the parameter in the range of a loop over each element, and
        // whether the last comes first. For a null array it is a null range.
        let is_down = self.index().is_some_and(|b| b.dir == Dir::Downto);
        let over = |range: ExprId| match expr(range) {
            Expr::Range {
                left,
                direction,
                right,
            } => {
                let ((a, left), (b, right)) = (attribute(*left)?, attribute(*right)?);
                let is_first = match (left, direction, right) {
                    ("low", hir::Direction::To, "high") => !is_down,
                    ("high", hir::Direction::Downto, "low") => is_down,
                    _ => return None,
                };
                Some((vec![a, b], !is_first))
            }
            _ => match attribute(range)? {
                (a, "range") => Some((vec![a], false)),
                (a, "reverse_range") => Some((vec![a], true)),
                _ => None,
            },
        };
        // The slots of the parameters of the loops over the whole range.
        let whole: Vec<u32> = (loops.iter())
            .filter(|l| over(l.2).is_some())
            .map(|l| l.1)
            .collect();
        // The uses of the parameter that do not depend on its index range, those
        // that do not depend on its elements but for that of the iteration, and
        // the uses of the parameter of a loop to take its element.
        let mut free: FastSet<ExprId> = FastSet::default();
        free.extend(loops.iter().filter_map(|l| over(l.2)).flat_map(|o| o.0));
        let mut fold: FastSet<ExprId> = FastSet::default();
        let mut index: FastSet<ExprId> = FastSet::default();
        // Those that are the same in each iteration and for each number of them.
        let mut even = free.clone();
        let ends = ["left", "right", "low", "high"];
        for i in 0..body.exprs.len() as u32 {
            let e = ExprId(i);
            if let Some((prefix, d)) = attribute(e) {
                fold.insert(prefix);
                if d == "length" {
                    free.insert(prefix);
                }
            }
            let Expr::Apply { prefix, args } = expr(e) else {
                continue;
            };
            let [
                Assoc {
                    formal: None,
                    actual: hir::Actual::Expr(x),
                },
            ] = args.as_slice()
            else {
                continue;
            };
            if !is_parameter(*prefix) {
                continue;
            }
            if is_name(*x) && whole.contains(&slot(*x)) {
                free.insert(*prefix);
                fold.insert(*prefix);
                even.insert(*prefix);
                index.insert(*x);
            } else if let Some((inner, d)) = attribute(*x)
                && ends.contains(&d)
            {
                free.insert(*prefix);
                free.insert(inner);
                // An execution that comes to the loop has not returned it.
                let is_before = |(pc, op): (usize, &Op)| {
                    matches!(op, Op::Return { value: Some(v), .. } if *v == e)
                        && loops.first().is_some_and(|l| pc < l.0)
                };
                if ir.code.iter().enumerate().any(is_before) {
                    fold.insert(*prefix);
                }
            }
        }
        // Each use of one of `slots`, and each name that could be one, is among
        // those known.
        let all_in = |slots: &[u32], known: &FastSet<ExprId>| {
            (0..body.exprs.len() as u32).map(ExprId).all(|e| {
                let name = match expr(e) {
                    Expr::Name(n) => Some(n),
                    Expr::Selected { suffix, .. } => suffix.as_ref(),
                    _ => None,
                };
                let can_be = |s: &u32| {
                    slot(e) == *s
                        || slot(e) == u32::MAX
                            && name.is_some_and(|n| *n == ir.slots[*s as usize].name)
                };
                !slots.iter().any(can_be) || known.contains(&e)
            })
        };
        let is_index = all_in(&whole, &index);
        Reads {
            is_free: all_in(&[0], &free) && is_index,
            is_even: all_in(&[0], &even) && is_index,
            fold: match loops.as_slice() {
                [(_, _, range)] if !goes_back && all_in(&[0], &fold) => over(*range).map(|o| o.1),
                _ => None,
            },
        }
    }

    /// The execution for the array with the elements `inputs` and the index
    /// range `range`; none where evaluation gives no result.
    pub fn call(&mut self, range: Bounds, inputs: Vec<Value>) -> Option<Execution> {
        let at = ExprId(0);
        let ev = &mut self.ev;
        let data = ArrayData::pack(self.parameter.element.packing(), inputs);
        let given = vec![Some((Value::array1(range, data), at))];
        ev.open_site(Site {
            expr: at,
            callee: self.callee.0.name.clone(),
        });
        let cx = ev.cx.clone();
        let scope = ev.inst.cur;
        let callee = self.callee.clone();
        let frame = ev.enter_with(
            at,
            &self.key,
            callee,
            &[],
            Dest::Hole,
            &self.link,
            Some(given),
        );
        let result = frame.and_then(|f| {
            ev.run.frames.push(f);
            ev.run.seen = Some(Vec::new());
            let before = ev.run.steps;
            let result = ev.exec(0)?;
            Ok(result.map(|result| Execution {
                result,
                variables: ev.run.seen.take().unwrap_or_default(),
                steps: ev.run.steps - before,
            }))
        });
        ev.run.seen = None;
        ev.run.frames.clear();
        ev.cx = cx;
        ev.inst.cur = scope;
        ev.close_site();
        ev.issues.clear();
        ev.effects.clear();
        result.ok().flatten()
    }
}

/// How the body of a resolution function reads its parameter.
#[derive(Clone, Copy, Default)]
pub(crate) struct Reads {
    /// For no element and for one, the result does not depend on the index
    /// range: that only gives the length, the number of iterations, and the
    /// index of the element itself.
    pub is_free: bool,
    /// It only gives the number of iterations and the element of each, so what an
    /// iteration does depends on that element and the variables alone.
    pub is_even: bool,
    /// Each element is read in an iteration of its own of the only loop, and
    /// nothing else depends on an element. Whether the last comes first.
    pub fold: Option<bool>,
}

/// What a call did.
pub(crate) struct Execution {
    pub result: Value,
    /// The variables of the function at the start of each iteration of its loop,
    /// and at the end of the last one if that ends.
    pub variables: Vec<Vec<Value>>,
    /// The number of operations executed.
    pub steps: u64,
}

impl Ev<'_> {
    /// Note the variables of the outermost frame, if they are asked for.
    #[inline]
    pub(super) fn look(&mut self, frame: usize) {
        if frame == 0 && self.run.seen.is_some() {
            self.look_at_variables();
        }
    }

    #[cold]
    fn look_at_variables(&mut self) {
        let slots = self.run.frames[0].slots.iter();
        let variables = slots.filter_map(|s| match s {
            Slot::Object {
                value,
                writable: true,
                ..
            } => Some(value.clone()),
            _ => None,
        });
        let variables = variables.collect();
        self.run.seen.get_or_insert_default().push(variables);
    }
}
