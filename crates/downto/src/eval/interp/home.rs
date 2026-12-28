//! Calls that run in the block that declares a package instance
//! ([`crate::eval::home`]): the actuals are evaluated here, then the body
//! runs in an evaluator of that block, where every name means what it means
//! at the instantiation (LRM 1076-2008 4.9, 6.5.6.2).
use super::*;
use crate::eval::ArenaValues;
use crate::eval::env::{HomeName, Lent};
use crate::eval::home::{Home, HomeCall};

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
        let Some(HomeCall {
            mut home,
            mut up,
            key: mut k,
        }) = self.homed_call(key)
        else {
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
            up += next.up;
            (home, k) = (next.home, next.key);
        };
        self.lend_names(&mut ev, &home, up);
        let top = self.run.site.is_none();
        if top {
            self.open_site(Site {
                expr: e,
                callee: key.name.clone(),
            });
        }
        ev.cx = self.cx.clone();
        let r = match ev.implicit_actual(&k) {
            Some(o) => self.home_operation(&mut ev, e, &k, o, actuals).map(Some),
            None => self.home_body(&mut ev, e, &k, actuals),
        };
        if top {
            self.close_site();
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
        let env = home.env(lib);
        let copied = env.decls.len() + env.aliases.len() + env.packages.len();
        self.db
            .note_steps("elab home evaluator", 1 + copied + ev.conditional.len());
        ev.meter = self.meter.clone();
        ev.replace_env(Some(Rc::new(env)));
        ev
    }

    /// Have the external names met in `ev`, the evaluator of `home`, `up`
    /// instances above the one being elaborated, read what elaboration bound
    /// them to for the call under way here.
    fn lend_names(&self, ev: &mut Ev<'a>, home: &Arc<Home>, up: u32) {
        let (env, above) = match &self.lent {
            Some(l) => (l.env.clone(), l.up),
            None => (self.env.clone(), 0),
        };
        ev.place = self.place;
        ev.lent = Some(Lent {
            env,
            home: home.clone(),
            up: above + up,
        });
    }

    /// Evaluate `f` where the external name `n`, met in a home, is written.
    pub(crate) fn at_home<T>(&mut self, n: &HomeName, f: impl FnOnce(&mut Self) -> T) -> T {
        let mut ev = self.home_evaluator(&n.home);
        self.lend_names(&mut ev, &n.home, n.key.up);
        ev.inst.cur = (n.key.within.as_ref())
            .and_then(|c| ev.scope_id(c))
            .unwrap_or(0);
        let r = f(&mut ev);
        ev.inst.cur = 0;
        ev.issues.clear();
        ev.home_names.clear();
        self.homes.push((n.home.clone(), ev));
        r
    }

    /// Run `f` in the evaluator `ev` of a home as part of the call under way
    /// here: with its limits, its files, the objects its allocators created
    /// and its protected objects, and with its failures reported here. No
    /// name there denotes an object whose type is declared in a subprogram
    /// called here, so its state, which reads the frame of that call, is not
    /// used.
    fn lend<T>(&mut self, ev: &mut Ev<'a>, f: impl FnOnce(&mut Ev<'a>) -> R<T>) -> R<T> {
        fn exchange(a: &mut Run, b: &mut Run) {
            std::mem::swap(&mut a.site, &mut b.site);
            std::mem::swap(&mut a.steps, &mut b.steps);
            std::mem::swap(&mut a.counted, &mut b.counted);
            std::mem::swap(&mut a.most, &mut b.most);
            std::mem::swap(&mut a.elements, &mut b.elements);
            std::mem::swap(&mut a.store, &mut b.store);
            std::mem::swap(&mut a.objects, &mut b.objects);
            std::mem::swap(&mut a.free_objects, &mut b.free_objects);
            std::mem::swap(&mut a.host, &mut b.host);
        }
        exchange(&mut self.run, &mut ev.run);
        ev.run.host += 1;
        ev.inst.cur = 0;
        let r = f(ev);
        ev.run.host -= 1;
        ev.run.frames.clear();
        exchange(&mut self.run, &mut ev.run);
        self.home_names.append(&mut ev.home_names);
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
        let (callee, link, formals) = self.lend(ev, |ev| {
            let (callee, link) = match ev.callee_body(e, k) {
                Ok((b, link)) => (ev.body(b), link),
                Err(Stop::NotStatic(Why::Call)) => ev.bodyless(k)?,
                Err(s) => return Err(s),
            };
            ev.inst.cur = link.bscope;
            let formals = ev.formals(&callee.0);
            ev.inst.cur = 0;
            Ok((callee, link, formals?))
        })?;
        let ir = callee.0.clone();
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
                    Some((self.expr_in(x, Some(sub))?, x))
                }
                Actual::Place(x) => {
                    let place = self.place(x)?;
                    let v = if p.mode == hir::Mode::Out {
                        self.read(&place)
                    } else {
                        self.read_known(&place)?
                    };
                    outs.push((i as u32, place, x));
                    Some((v, x))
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
            let mut frame = ev.enter_with(e, k, callee, &[], Dest::Hole, &link, Some(given))?;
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
