//! Calls that run in the block that declares a package instance
//! ([`crate::eval::home`]): the actuals are evaluated here, then the body
//! runs in an evaluator of that block, where every name means what it means
//! at the instantiation (LRM 1076-2008 4.9, 6.5.6.2).
use super::*;
use crate::eval::ArenaValues;
use crate::eval::home::Home;

impl<'a> Ev<'a> {
    /// The call of `key` at `e` when it runs in the home of a package
    /// instance passed to this block, with its result; None for any other
    /// call.
    pub(super) fn home_call(
        &mut self,
        e: ExprId,
        key: &DeclKey,
        actuals: &[Actual],
    ) -> R<Option<Option<Value>>> {
        let Some((mut home, mut k)) = self.homed_call(key) else {
            return Ok(None);
        };
        if self.run.host >= HOST {
            return self.limit(
                e,
                format!(
                    "more than {HOST} calls nested through package instances passed to other blocks"
                ),
            );
        }
        // The subprogram associated there may belong to a package passed to
        // that block in turn.
        let mut ev = loop {
            let mut ev = self.home_evaluator(&home);
            ev.inst.cur = 0;
            let Some(next) = ev.homed_call(&k) else {
                break ev;
            };
            self.homes.push((home, ev));
            (home, k) = next;
        };
        let top = self.run.site.is_none();
        if top {
            self.run.site = Some(Site {
                expr: e,
                callee: key.name.clone(),
            });
            self.run.steps = 0;
            self.run.elements = 0;
        }
        ev.cx = self.cx.clone();
        let r = match ev.implicit_actual(&k) {
            Some(o) => self.home_operation(&mut ev, e, &k, o, actuals).map(Some),
            None => self.home_body(&mut ev, e, &k, actuals),
        };
        if top {
            self.run.site = None;
        }
        self.homes.push((home, ev));
        r.map(Some)
    }

    /// The evaluator of `home`: the one an earlier call ran in, whose
    /// caches still hold, or a new one. A declaration of the block that
    /// elaboration gave no other value has the one static evaluation gives.
    fn home_evaluator(&mut self, home: &Arc<Home>) -> Box<Ev<'a>> {
        if let Some(i) = self.homes.iter().position(|(h, _)| h == home) {
            return self.homes.swap_remove(i).1;
        }
        let values: Arc<ArenaValues> = crate::eval::arena_values(self.db, self.project, home.arena);
        let mut ev = Box::new(Ev::reading(self.db, self.project, home.arena, values));
        let lib = self.env.as_ref().and_then(|env| env.lib_values());
        ev.replace_env(Some(Rc::new(home.env(lib))));
        ev
    }

    /// Run `f` in the evaluator `ev` of a home as part of the call under way
    /// here: with its limits, its files and the objects its allocators
    /// created, and with its failures reported here. Protected objects stay:
    /// their methods run where they were created.
    fn lend<T>(&mut self, ev: &mut Ev<'a>, f: impl FnOnce(&mut Ev<'a>) -> R<T>) -> R<T> {
        fn exchange(a: &mut Run, b: &mut Run) {
            std::mem::swap(&mut a.site, &mut b.site);
            std::mem::swap(&mut a.steps, &mut b.steps);
            std::mem::swap(&mut a.elements, &mut b.elements);
            std::mem::swap(&mut a.store, &mut b.store);
            std::mem::swap(&mut a.host, &mut b.host);
        }
        exchange(&mut self.run, &mut ev.run);
        ev.run.host += 1;
        ev.run.objects.clear();
        ev.run.objects.resize_with(self.run.objects.len(), || None);
        ev.run.free_objects.clear();
        ev.inst.cur = 0;
        let r = f(ev);
        ev.run.host -= 1;
        ev.run.frames.clear();
        exchange(&mut self.run, &mut ev.run);
        ev.externals.clear();
        ev.early = None;
        for i in std::mem::take(&mut ev.issues) {
            // One without a place in the call is at an expression of the
            // code evaluated here.
            if i.related.is_none() && self.run.site.as_ref().is_some_and(|s| s.expr != i.expr) {
                self.report(
                    Some(Loc::Expr(i.expr)),
                    Fault::new(i.code, i.message),
                    i.severity,
                );
            } else if !self.issues.contains(&i) {
                self.issues.push(i);
            }
        }
        r
    }

    /// A call of a predefined operation of a type of the block.
    fn home_operation(
        &mut self,
        ev: &mut Ev<'a>,
        e: ExprId,
        k: &DeclKey,
        operation: (crate::ty::Ty, u32),
        actuals: &[Actual],
    ) -> R<Value> {
        let mut args = Vec::with_capacity(actuals.len());
        for a in actuals {
            match a {
                Actual::Value(x) => args.push(self.expr_in(*x, None)?),
                _ => return Err(Stop::NotStatic(Why::Generic)),
            }
        }
        self.lend(ev, |ev| ev.implicit_values(e, k, operation, args))
    }

    /// A call that runs a body.
    fn home_body(
        &mut self,
        ev: &mut Ev<'a>,
        e: ExprId,
        k: &DeclKey,
        actuals: &[Actual],
    ) -> R<Option<Value>> {
        let (body, link, ir, formals) = self.lend(ev, |ev| {
            let (body, link) = ev.callee_body(e, k)?;
            let ir = ev.ir(body);
            ev.inst.cur = link.bscope;
            let formals = ev.formals(&ir);
            ev.inst.cur = 0;
            Ok((body, link, ir, formals?))
        })?;
        // A protected object is of the evaluator that created it.
        let known = |v: Value| match v {
            Value::Protected(_) => Err(Stop::NotStatic(Why::Protected)),
            v => Ok(v),
        };
        let mut given: Given = Vec::with_capacity(ir.params.len());
        let mut outs: Vec<(u32, Place, ExprId)> = Vec::new();
        let mut shared: Vec<Place> = Vec::new();
        for (i, p) in ir.params.iter().enumerate() {
            given.push(match actuals.get(i).copied().unwrap_or(Actual::Default) {
                Actual::Value(x) => {
                    let sub = &formals.params[i];
                    if !matches!(sub, Sub::Scalar(_))
                        && let Some(place) = self.named_place(x)
                    {
                        shared.push(place);
                    }
                    Some((known(self.expr_in(x, Some(sub))?)?, x))
                }
                Actual::Place(x) => {
                    let place = self.place(x)?;
                    let v = if p.mode == hir::Mode::Out {
                        self.read(&place)
                    } else {
                        self.read_known(&place)?
                    };
                    outs.push((i as u32, place, x));
                    Some((known(v)?, x))
                }
                Actual::Default => None,
            });
        }
        overlap(&outs, &shared, &[])?;
        // The variables among the actuals, as a frame below that of the call.
        let slots: Vec<Slot> = outs
            .iter()
            .map(|(_, place, _)| Slot::Object {
                value: self.read(place),
                sub: place.sub.clone(),
                writable: true,
            })
            .collect();
        let copies = (outs.iter().enumerate())
            .map(|(n, (i, place, x))| {
                let place = Place {
                    frame: 0,
                    slot: n as u32,
                    path: Vec::new(),
                    sub: place.sub.clone(),
                };
                (*i, place, *x)
            })
            .collect();
        let (result, slots) = self.lend(ev, |ev| {
            let caller = ev.outermost(ir, slots, None);
            ev.run.frames.push(caller);
            let mut frame = ev.enter_with(e, k, body, &[], Dest::Hole, &link, Some(given))?;
            frame.outs = copies;
            ev.run.frames.push(frame);
            let v = ev.exec(1)?;
            let slots = ev.run.frames.pop().map(|f| f.slots).unwrap_or_default();
            Ok((v, slots))
        })?;
        for ((_, place, _), slot) in outs.iter().zip(slots) {
            if let Slot::Object { value, .. } = slot {
                self.write_known(place, value);
            }
        }
        Ok(result)
    }
}
