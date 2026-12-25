//! Long chains of names. The prefix of an indexed name, a slice, a selected
//! name or a call is a name itself (LRM 8.1), so `c(1 to 6)(1 to 6)...` and
//! `p.nxt.all.nxt...` are trees as deep as they have links, written without
//! parentheses. As [`super::chain`] does for operators, the passes of
//! typing walk the prefixes of such a tree with a stack of their own, so
//! that a chain of any length is typed with the stack of one link, in work
//! linear in its links:
//!
//! - the candidate types, the unknown operands and the sums of
//!   interpretations of each link are computed deepest first, each through
//!   its memo, so the walk of the link above stops at once at its prefix;
//! - a link is checked against its context in two halves, before its prefix
//!   ([`Engine::open`]) and after it ([`Engine::close`]). A link on a prefix
//!   that is no link runs the one, checks the prefix and runs the other; a
//!   chain keeps the second halves on an explicit stack.
use super::*;

/// What remains of typing a link once its prefix is checked.
pub(super) enum Rest {
    /// `.all` of an access value that designates a value of this type.
    Dereference(Ty),
    /// `.all` that no interpretation of the prefix, whose types these are,
    /// gives a value of the required type; whether none is an access type.
    NoDereference { prefix: Set, none: bool },
    /// An element of this name and type.
    Element(Name, Ty),
    /// An element selected from a prefix that is not known.
    Unknown(Deferral),
    /// No interpretation of the prefix, whose types these are, has an
    /// element of the name.
    NoElement(Set, Name),
    /// Elements of these types, none of the required type.
    ElementMismatch(Set),
    /// Elements of several interpretations of the prefix fit.
    Ambiguous,
    /// An indexed name.
    Index {
        args: Rc<[Assoc]>,
        indices: Vec<Option<Ty>>,
        element: Ty,
    },
    /// A slice of `array`.
    Slice {
        args: Rc<[Assoc]>,
        array: Ty,
        index: Option<Ty>,
    },
}

/// How typing a name goes on.
pub(super) enum Step {
    Done(Option<Ty>),
    /// The prefix is checked against `want`, then the rest is typed.
    Prefix {
        prefix: ExprId,
        want: Want,
        rest: Box<Rest>,
    },
}

impl Engine<'_> {
    /// Whether `e` is a link: a name whose prefix is typed with it.
    fn link(&self, e: ExprId) -> bool {
        match self.src.expr(e) {
            Expr::Apply { .. } | Expr::Selected { all: true, .. } => true,
            Expr::Selected {
                suffix: Some(_), ..
            } => matches!(self.res.get(&e), Some(Res::Deferred(Defer::Field))),
            _ => false,
        }
    }

    /// The prefix the interpretations of link `e` depend on, when it is a
    /// link itself, and whether it depends on it only if `prefix` selects
    /// a record element: a method selected from an object is applied as a
    /// name of its own (LRM 8.3).
    fn below(&self, e: ExprId) -> Option<(ExprId, bool)> {
        let (prefix, applied) = match self.src.expr(e) {
            Expr::Apply { prefix, .. } => (
                *prefix,
                matches!(self.src.expr(*prefix), Expr::Selected { all: false, .. }),
            ),
            Expr::Selected { prefix, .. } if self.link(e) => (*prefix, false),
            _ => return None,
        };
        self.link(prefix).then_some((prefix, applied))
    }

    /// The links below `e` whose memo in `done` is empty, deepest first,
    /// when there are at least two: one is reached in one step from `e`.
    fn uncached_links(
        &self,
        e: ExprId,
        done: impl Fn(&Self, ExprId) -> bool,
    ) -> Vec<(ExprId, bool)> {
        let next = |x: ExprId| self.below(x).filter(|(p, _)| !done(self, *p));
        let Some(first) = next(e) else {
            return Vec::new();
        };
        let Some(second) = next(first.0) else {
            return Vec::new();
        };
        let mut links = vec![first, second];
        let mut x = second.0;
        while let Some(l) = next(x) {
            links.push(l);
            x = l.0;
        }
        self.db.note_steps("typing name link", links.len());
        links.reverse();
        links
    }

    /// Whether the interpretations of the name that applies `e` depend on
    /// those of `e`, given what [`Engine::below`] says of it.
    fn typed_below(&mut self, e: ExprId, applied: bool) -> bool {
        !applied || matches!(&*self.meaning(e), Meaning::Field)
    }

    /// Compute the candidate types of the links below `e`, deepest first.
    pub(super) fn link_cands(&mut self, e: ExprId) {
        let links =
            self.uncached_links(e, |s, x| matches!(s.sets.get(x.0 as usize), Some(Some(_))));
        for (x, applied) in links {
            if self.typed_below(x, applied) {
                self.cands(x);
            }
        }
    }

    /// Find whether the links below `e` have an unknown operand, deepest
    /// first.
    pub(super) fn link_opaque(&mut self, e: ExprId) {
        let links = self.uncached_links(e, |s, x| s.opaques.contains_key(&x));
        for (x, applied) in links {
            if self.typed_below(x, applied) {
                self.opaque(x);
            }
        }
    }

    /// The types link `e`, as a value of type `t`, asks of its prefix.
    fn asked(&mut self, e: ExprId, prefix: ExprId, t: &Ty) -> Vec<Ty> {
        match self.src.expr(e) {
            Expr::Selected { all: true, .. } => return self.accesses(prefix, t),
            Expr::Selected {
                suffix: Some(name), ..
            } => {
                let name = name.clone();
                return self.records(prefix, &name, t);
            }
            _ => {}
        }
        let Some(i) = self.interps.get(&e).cloned() else {
            return Vec::new();
        };
        let want = Want::Ty(t.clone());
        let mut out = Vec::new();
        for i in &i.list {
            if let Interp::Index { array, deref, .. } | Interp::Slice { array, deref, .. } = i
                && self.ranks(e, i, &want).0
                && let Some(t) = self.prefix_ty(prefix, array, *deref)
            {
                out.push(t);
            }
        }
        out
    }

    /// Compute the sums the links below `e` take part in when `e` is a
    /// value of `t`, deepest first: the types each link asks of its prefix
    /// are found top down first.
    pub(super) fn link_sums(&mut self, e: ExprId, t: &Ty) {
        let deep = self.below(e).is_some_and(|(p, _)| self.below(p).is_some());
        if !deep {
            return;
        }
        let mut levels: Vec<(ExprId, Vec<Ty>)> = vec![(e, vec![t.clone()])];
        loop {
            let (x, types) = levels.last().expect("a level");
            let (x, types) = (*x, types.clone());
            let Some((prefix, applied)) = self.below(x) else {
                break;
            };
            if !self.typed_below(prefix, applied) {
                break;
            }
            let mut next: Vec<Ty> = Vec::new();
            for t in types {
                if levels.len() > 1 && self.sums.contains_key(&(x, t.clone())) {
                    continue;
                }
                for a in self.asked(x, prefix, &t) {
                    if !next.contains(&a) && !self.sums.contains_key(&(prefix, a.clone())) {
                        next.push(a);
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            levels.push((prefix, next));
        }
        self.db.note_steps("typing name link", levels.len());
        for (x, types) in levels.into_iter().skip(1).rev() {
            for t in types {
                self.sum(x, &t);
            }
        }
    }

    /// The access types among the types of `prefix` that designate `t`.
    pub(super) fn accesses(&mut self, prefix: ExprId, t: &Ty) -> Vec<Ty> {
        let p = self.cands(prefix);
        p.tys
            .iter()
            .filter(|a| self.designates(a).is_some_and(|d| d == *t))
            .cloned()
            .collect()
    }

    /// The types of `prefix` that have an element `name` of type `t`.
    pub(super) fn records(&mut self, prefix: ExprId, name: &Name, t: &Ty) -> Vec<Ty> {
        let p = self.cands(prefix);
        self.elements(&p, name)
            .into_iter()
            .filter(|(_, x)| x == t)
            .map(|(r, _)| r)
            .collect()
    }

    /// The type an access type designates; None for another type.
    pub(super) fn designates(&mut self, a: &Ty) -> Option<Ty> {
        match &self.shared_def(a)?.kind {
            TypeKind::Access { designated } => Some(designated.base.clone()),
            _ => None,
        }
    }

    /// Type the indexed name, slice, call, conversion or selected name `e`
    /// in a context requiring `want`, inside a complete context: each link
    /// of a chain as [`Engine::check`] types it, with a stack of the links
    /// that wait for their prefixes.
    pub(super) fn link_check(&mut self, e: ExprId, want: &Want) -> Option<Ty> {
        let (prefix, w, rest) = match self.open(e, want) {
            Step::Done(t) => return t,
            Step::Prefix { prefix, want, rest } => (prefix, want, rest),
        };
        if !self.link(prefix) {
            self.check(prefix, &w);
            return self.close(e, rest, want);
        }
        let mut stack = vec![(prefix, rest, w)];
        while let Some((cur, _, w)) = stack.last() {
            let (cur, w) = (*cur, w.clone());
            if self.work > BUDGET || !self.link(cur) {
                self.check(cur, &w);
                break;
            }
            match self.open(cur, &w) {
                Step::Done(_) => break,
                Step::Prefix { prefix, want, rest } => stack.push((prefix, rest, want)),
            }
        }
        // Each entry holds the rest of the link whose prefix it names: the
        // link of the entry below it, or `e`.
        while let Some((_, rest, _)) = stack.pop() {
            match stack.last() {
                Some((x, _, w)) => {
                    let (x, w) = (*x, w.clone());
                    self.close(x, rest, &w);
                }
                None => return self.close(e, rest, want),
            }
        }
        None
    }

    /// The first half of typing a name: choose its interpretation, and what
    /// it requires of its prefix.
    fn open(&mut self, e: ExprId, want: &Want) -> Step {
        self.db.note_steps("typing name link", 1);
        match self.expr(e) {
            Expr::Selected {
                prefix, all: true, ..
            } => self.open_dereference(e, prefix, want),
            Expr::Selected { prefix, suffix, .. }
                if matches!(&*self.meaning(e), Meaning::Field) =>
            {
                self.open_element(e, prefix, suffix, want)
            }
            Expr::Apply { prefix, args } => self.open_apply(e, prefix, &args, want),
            _ => Step::Done(self.name(e, want)),
        }
    }

    /// The second half of typing a name, once its prefix is checked.
    fn close(&mut self, e: ExprId, rest: Box<Rest>, want: &Want) -> Option<Ty> {
        match *rest {
            Rest::Dereference(d) => self.typed(e, d, want, Via::Dereference),
            Rest::NoDereference { prefix: p, none } => {
                if p.any {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                } else if none && !p.tys.is_empty() {
                    let types = self.set_words(&p);
                    self.issue(
                        code::DEREFERENCE,
                        e,
                        format!(
                            "{types} is not an access type: .all selects the object an access value designates (LRM 8.3)"
                        ),
                    );
                } else {
                    let s = self.cands(e);
                    self.mismatch(e, &s, want);
                }
                None
            }
            Rest::Element(name, t) => self.typed(e, t, want, Via::Element(name)),
            Rest::Unknown(d) => {
                self.defer_tree(e, d);
                if d == Deferral::Context {
                    // The prefix keeps what its own check found.
                    self.set_fact(e, Fact::Deferred(d));
                }
                None
            }
            Rest::NoElement(p, name) => {
                if p.tys.is_empty() {
                    self.set_fact(e, Fact::Error);
                    return None;
                }
                let types = self.set_words(&p);
                self.issue(
                    code::NO_ELEMENT,
                    e,
                    format!("{types} has no element named {name}"),
                );
                None
            }
            Rest::ElementMismatch(s) => {
                self.mismatch(e, &s, want);
                None
            }
            Rest::Ambiguous => {
                self.set_fact(e, Fact::Deferred(Deferral::Context));
                None
            }
            Rest::Index {
                args,
                indices,
                element,
            } => {
                self.indices(&args, &indices);
                self.typed(e, element, want, Via::Index)
            }
            Rest::Slice { args, array, index } => {
                for a in args.iter() {
                    if let Actual::Expr(x) = a.actual {
                        self.range(x, index.clone());
                    }
                }
                self.typed(e, array, want, Via::Slice)
            }
        }
    }

    /// `prefix.all` (LRM 8.3).
    fn open_dereference(&mut self, e: ExprId, prefix: ExprId, want: &Want) -> Step {
        if let Some(name) = self.acc_mark_prefix(prefix) {
            self.issue(
                code::DEREFERENCE,
                e,
                format!("{name} is a type, not an object of an access type: .all selects the object an access value designates (LRM 8.3)"),
            );
            return Step::Done(None);
        }
        let p = self.cands(prefix);
        let mut none = true;
        let mut fitting: Vec<(Ty, Ty)> = Vec::new();
        for t in p.tys.iter() {
            if let Some(d) = self.designates(t) {
                none = false;
                if self.fits(&d, want) {
                    fitting.push((t.clone(), d));
                }
            }
        }
        match (fitting.pop(), fitting.is_empty()) {
            (Some((a, d)), true) => Step::Prefix {
                prefix,
                want: Want::Ty(a),
                rest: Box::new(Rest::Dereference(d)),
            },
            _ => Step::Prefix {
                prefix,
                want: Want::Unknown,
                rest: Box::new(Rest::NoDereference { prefix: p, none }),
            },
        }
    }

    /// A record element selected from a value (LRM 8.3).
    fn open_element(
        &mut self,
        e: ExprId,
        prefix: ExprId,
        suffix: Option<Name>,
        want: &Want,
    ) -> Step {
        let Some(name) = suffix else {
            self.set_fact(e, Fact::Error);
            return Step::Done(None);
        };
        let p = self.cands(prefix);
        let unknown = |rest: Rest| Step::Prefix {
            prefix,
            want: Want::Unknown,
            rest: Box::new(rest),
        };
        if p.any {
            return unknown(Rest::Unknown(Deferral::Context));
        }
        if self.protected(&p) {
            return unknown(Rest::Unknown(Deferral::Protected));
        }
        let found = self.elements(&p, &name);
        let mut fitting = found.iter().filter(|(_, t)| self.fits(t, want));
        match (fitting.next(), fitting.next()) {
            (Some((record, t)), None) => Step::Prefix {
                prefix,
                want: Want::Ty(record.clone()),
                rest: Box::new(Rest::Element(name, t.clone())),
            },
            (Some(_), Some(_)) => unknown(Rest::Ambiguous),
            (None, _) if found.is_empty() => unknown(Rest::NoElement(p, name)),
            (None, _) => {
                let mut s = Set::default();
                for (_, t) in &found {
                    self.add(&mut s, t);
                }
                unknown(Rest::ElementMismatch(s))
            }
        }
    }

    /// An applied name: a call, an indexed name, a slice or a conversion.
    fn open_apply(&mut self, e: ExprId, prefix: ExprId, args: &[Assoc], want: &Want) -> Step {
        if let Expr::Attribute { .. } = self.src.expr(prefix) {
            return Step::Done(self.attr_check(e, prefix, args, want));
        }
        self.cands(e);
        let step = self.open_call(e, args, What::Applied(prefix), want);
        // The prefix of an applied name that does not index or slice it.
        if matches!(step, Step::Done(_))
            && let Some(Fact::Typed(t)) = self.out.facts.get(e.0 as usize)
            && matches!(t.via, Via::Overload(_) | Via::Conversion)
            && !matches!(self.src.expr(prefix), Expr::Name(_) | Expr::Selected { .. })
        {
            self.check(prefix, &Want::Unknown);
        }
        step
    }

    /// Choose among the interpretations of `e`. A call and a conversion are
    /// typed with their arguments, an indexed name and a slice up to their
    /// prefix.
    pub(super) fn open_call(&mut self, e: ExprId, args: &[Assoc], what: What, want: &Want) -> Step {
        let i = self.interps.get(&e).cloned().unwrap_or_default();
        if let Some(d) = i.deferral {
            self.unknown_args(args);
            self.defer_tree(e, d);
            return Step::Done(None);
        }
        match self.select(e, &i.list, args, want) {
            Ok(k) => self.open_interp(e, &i.list[k], args, want),
            Err(f) => {
                let whole = if i.tainted {
                    self.set_fact(e, Fact::Deferred(Deferral::Context));
                    false
                } else {
                    let what = self.what_words(what);
                    self.failed(e, f, &i.list, args, &what, want)
                };
                if !whole {
                    self.unknown_args(args);
                }
                Step::Done(None)
            }
        }
    }

    /// Commit interpretation `i` of `e`, up to its prefix if it types one.
    fn open_interp(&mut self, e: ExprId, i: &Interp, args: &[Assoc], want: &Want) -> Step {
        let (array, deref, rest) = match i {
            Interp::Index {
                array,
                indices,
                element,
                deref,
            } => (
                array,
                *deref,
                Rest::Index {
                    args: args.into(),
                    indices: indices.clone(),
                    element: element.clone(),
                },
            ),
            Interp::Slice {
                array,
                index,
                deref,
            } => (
                array,
                *deref,
                Rest::Slice {
                    args: args.into(),
                    array: array.clone(),
                    index: index.clone(),
                },
            ),
            _ => return Step::Done(self.commit(e, i, args, want)),
        };
        let Expr::Apply { prefix, .. } = *self.src.expr(e) else {
            return Step::Done(self.close(e, Box::new(rest), want));
        };
        let want = self
            .prefix_ty(prefix, array, deref)
            .map_or(Want::Unknown, Want::Ty);
        Step::Prefix {
            prefix,
            want,
            rest: Box::new(rest),
        }
    }
}

/// What a call is, for messages.
#[derive(Clone, Copy)]
pub(super) enum What {
    Operator(&'static str),
    /// A name applied to arguments, with this prefix.
    Applied(ExprId),
}

impl Engine<'_> {
    fn what_words(&mut self, what: What) -> String {
        let prefix = match what {
            What::Operator(symbol) => return format!("operator \"{symbol}\""),
            What::Applied(prefix) => prefix,
        };
        match self.expr(prefix) {
            Expr::Name(n)
            | Expr::Selected {
                suffix: Some(n), ..
            } => match &*self.meaning(prefix) {
                Meaning::Callees { .. } => format!("function {n}"),
                _ => format!("name {n}"),
            },
            _ => "indexed name".into(),
        }
    }
}
