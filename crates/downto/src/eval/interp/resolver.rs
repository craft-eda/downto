//! Calls of a resolution function with values that the caller chooses (LRM
//! 1076-2008 4.6). Evaluation is static, so a function that needs a generic, a
//! signal or an effect gives no value.
use super::*;
use crate::db::{Db, Project};
use crate::eval::subtype::ArraySub;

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

    /// Whether the body has one `for` loop, and none in it.
    pub fn has_one_loop(&self) -> bool {
        let code = self.callee.0.code.iter();
        code.filter(|o| matches!(o, Op::ForStart { .. })).count() == 1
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
