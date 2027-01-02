//! Processes, and the concurrent statements that are equivalent to one with
//! that process (LRM 11.3 to 11.6): their sensitivity and declarations, and
//! the concurrent signal assignments with their guards.
use super::stmt::{Form, How};
use super::*;
use crate::elab::process::{Also, Lsp, Sens, Shapes};
use crate::hir::{BodyId, EntryKind, Waveform};
use crate::hir::{Expr as HirExpr, ExprId as Hir, StmtId as HirStmt, StmtKind as Source};
use crate::infer::{Denotes, ObjClass, Via, decl_denotes};
use crate::resolve::{Def, Pos, ScopeId};

/// What an assignment assigns to.
pub(super) struct Assigned {
    pub target: ExprId,
    /// The subtype of the object that is the target, where it is known. That of
    /// a slice with a bound that is not static leaves the index range open.
    pub sub: Option<Sub>,
    pub how: How,
    pub span: SpanId,
}

/// The disconnection specifications of one declarative part (LRM 7.4).
#[derive(Default)]
pub(super) struct Disconnections {
    /// The type mark and the time of the specification that names a signal as
    /// a whole; none where one names a part of it or several name it.
    named: FastMap<DeclKey, Option<(Hir, Hir)>>,
    /// The time for the other signals of a type mark.
    rest: FastMap<DeclKey, Hir>,
    /// Whether one is not understood, so that it can be for any signal.
    unclear: bool,
}

/// The sensitivity, the declarations and the statements of a process.
struct Parts {
    sensitivity: Sensitivity,
    also: Vec<ExprId>,
    locals: Vec<ObjectId>,
    body: Vec<StmtId>,
}

/// How a guarded assignment disconnects its target while the guard is false.
enum Disconnect {
    /// The target is of signals that are not guarded.
    Never,
    /// After the time given, or at once.
    After(Option<(Arena, Hir)>),
}

/// A step from the object a name is of to a part of it, to tell names apart.
#[derive(PartialEq, Eq, Hash)]
pub(super) enum Key {
    Object(ObjectId),
    Global(GlobalId),
    Index(i64),
    Slice(Range),
    Field(u32),
    View(TypeId),
}

/// The type or subtype the type mark `k` denotes: what an alias names is the
/// same mark (LRM 6.6.2).
fn type_mark(db: &dyn Db, project: Project, k: DeclKey) -> DeclKey {
    match ty::decl_type(db, project, &k) {
        DeclTy::Alias(AliasTy::Type { subtype, .. }) => match (subtype.mark, subtype.base) {
            (Some(m), _) | (None, Ty::Decl(m)) => m,
            _ => k,
        },
        _ => k,
    }
}

impl Build<'_> {
    /// The shapes of the statements of the statement part being lowered.
    fn shapes(&mut self) -> Arc<Shapes> {
        let (db, project, unit) = (self.db, self.project, self.body.unit());
        let new = || crate::elab::process::shapes(db, project, unit);
        self.shapes.entry(unit).or_insert_with(new).clone()
    }

    /// The processes of the statements `list` of the block being lowered,
    /// whose declarative region is `region`. With `dead`, elaboration did
    /// not enter the block.
    pub(super) fn processes(
        &mut self,
        list: &[HirStmt],
        region: hir::RegionId,
        dead: Option<UnknownId>,
    ) -> R<()> {
        let body = hir::body(self.db, self.body);
        let shapes = self.shapes();
        for &s in list {
            let st = body.stmt(s);
            let origin = match &st.kind {
                Source::Process { .. } => ProcessOrigin::Process,
                Source::SignalAssign { .. } => ProcessOrigin::Assignment,
                Source::Call(_) => ProcessOrigin::Call,
                // Or a component instantiation.
                Source::InstanceOrCall(_) if shapes.get(s).is_some() => ProcessOrigin::Call,
                Source::Assert { .. } => ProcessOrigin::Assertion,
                Source::Psl => ProcessOrigin::Psl,
                _ => continue,
            };
            let arena = self.statement_arena();
            let span = self.at(match st.label {
                Some(_) => Place::Label(arena, s),
                None => Place::Stmt(arena, s),
            });
            self.label = span;
            self.named_statement = st.label.clone();
            self.statement = None;
            let wrong = match dead {
                Some(_) => None,
                None => self.untyped_part(&st.kind)?,
            };
            let dead = match dead {
                Some(u) => Some(u),
                None if origin == ProcessOrigin::Psl => {
                    let gap = Gap::Read {
                        at: vec![(arena, Loc::Stmt(s))],
                        around: None,
                        stop: Stop::Failed,
                        limit: Some("is a PSL directive, which is not lowered"),
                    };
                    Some(self.unknown(gap, "what the statement does".into(), span))
                }
                None if wrong.is_some() => {
                    let what = match origin {
                        ProcessOrigin::Assignment => "what the assignment does",
                        ProcessOrigin::Call => "what the call does",
                        _ => "what the assertion does",
                    };
                    let gap = wrong.map(|x| self.wrong_part(s, x));
                    gap.map(|gap| self.unknown(gap, what.into(), span))
                }
                None => None,
            };
            let parts = match dead {
                Some(u) => {
                    let e = self.expr(Known::Unknown(u), ExprKind::Unknown(u), span);
                    let body = self.stmt(StmtKind::Unknown(u), span);
                    Parts {
                        sensitivity: Sensitivity::Inferred(vec![e]),
                        also: Vec::new(),
                        locals: Vec::new(),
                        body: vec![body],
                    }
                }
                None => {
                    self.running = true;
                    let parts = match &st.kind {
                        Source::Process { ast } => {
                            self.process(BodyId::Process(self.body.unit(), *ast), s, span)?
                        }
                        kind => self.equivalent(kind, s, region, span)?,
                    };
                    self.running = false;
                    parts
                }
            };
            let id = ProcessId(self.processes.len() as u32);
            self.labels(st.label.as_ref(), Attributed::Process(id));
            self.processes.push(Process {
                label: st.label.clone(),
                region: self.region,
                origin,
                postponed: st.postponed,
                sensitivity: parts.sensitivity,
                also: parts.also,
                locals: parts.locals,
                body: parts.body,
                span,
            });
        }
        self.named_statement = None;
        Ok(())
    }

    /// The sensitivity and the statement of the process equivalent to the
    /// concurrent statement `s` of the block with the declarative region
    /// `region` (LRM 11.4 to 11.6).
    fn equivalent(
        &mut self,
        kind: &Source,
        s: HirStmt,
        region: hir::RegionId,
        span: SpanId,
    ) -> R<Parts> {
        let Some(shape) = self.shapes().get(s).cloned() else {
            return broken("a concurrent statement has no sensitivity");
        };
        let Sens::Implicit {
            names,
            unknown,
            also,
            ..
        } = &shape.sensitivity
        else {
            return broken("an equivalent process has no inferred sensitivity");
        };
        let guard = match kind {
            Source::SignalAssign { guarded: true, .. } => Some(self.guard_of(region)?),
            _ => None,
        };
        let (mut names, also) = self.sensitive(names, guard.as_ref(), also, span)?;
        let why = "is the actual of a formal whose mode is not known here";
        names.extend(self.more(unknown.as_ref(), why, span));
        let body = match kind {
            Source::SignalAssign { .. } => self.assignment(kind, s, guard, span)?,
            _ => self.concurrent(kind, span)?,
        };
        Ok(Parts {
            sensitivity: Sensitivity::Inferred(names),
            also,
            locals: Vec::new(),
            body: vec![body],
        })
    }

    /// The sensitivity, the declarations and the statements of the process
    /// statement `s`, whose body is `id` (LRM 11.3). Its declarations are
    /// elaborated for each block that has it (LRM 14.5.3).
    fn process(&mut self, id: BodyId, s: HirStmt, span: SpanId) -> R<Parts> {
        let arena = Arena::Body(id);
        let body = hir::body(self.db, id);
        let outer = self.replay()?.enter_process(arena);
        let around = std::mem::replace(&mut self.body, id);
        let this = ProcessId(self.processes.len() as u32);
        self.begin(Scope::Process(this), Some(arena));
        let first = self.objects.len() as u32;
        // The declarative part is elaborated once, before the process runs.
        self.running = false;
        self.declare_all(arena, hir::ItemTree::ROOT, &[])?;
        self.running = true;
        let locals = (first..self.objects.len() as u32).map(ObjectId).collect();
        self.label = span;
        let mut also = Vec::new();
        let sensitivity = match &body.sensitivity {
            None => Sensitivity::None,
            Some(hir::Sensitivity::List(list)) => Sensitivity::List(
                match self.signals(list, "a name of the sensitivity list")? {
                    Ok(names) => names,
                    Err(x) => {
                        let gap = self.read(arena, x, Stop::Failed, None);
                        let what = "what the process is sensitive to".to_owned();
                        let at = self.at_expr(arena, x, span);
                        let u = self.unknown(gap, what, at);
                        vec![self.expr(Known::Unknown(u), ExprKind::Unknown(u), at)]
                    }
                },
            ),
            Some(hir::Sensitivity::All) => {
                let shape = self.shapes().get(s).cloned();
                let Some(Sens::All {
                    names,
                    unknown,
                    also: more,
                }) = shape.as_ref().map(|s| &s.sensitivity)
                else {
                    return broken("a process sensitive to all signals has no such set");
                };
                let (mut names, more) = self.sensitive(names, None, more, span)?;
                also = more;
                let why = "is read in a subprogram whose signals are not known here";
                names.extend(self.more(unknown.as_ref(), why, span));
                Sensitivity::Inferred(names)
            }
        };
        let list = self.sequence(&body, &body.top)?;
        self.end()?;
        self.body = around;
        self.replay()?.leave_process(outer);
        Ok(Parts {
            sensitivity,
            also,
            locals,
            body: list,
        })
    }

    /// The unknown for what a process is sensitive to besides the names that
    /// are known, where it is for the reason `why` at `unknown`.
    pub(super) fn more(
        &mut self,
        unknown: Option<&Lsp>,
        why: &'static str,
        span: SpanId,
    ) -> Option<ExprId> {
        let Lsp { arena, expr, .. } = unknown?;
        let gap = Gap::Read {
            at: vec![(*arena, Loc::Expr(*expr))],
            around: None,
            stop: Stop::Failed,
            limit: Some(why),
        };
        let what = "what else the process is sensitive to".to_owned();
        let at = self.at_expr(*arena, *expr, span);
        let u = self.unknown(gap, what, at);
        Some(self.expr(Known::Unknown(u), ExprKind::Unknown(u), at))
    }

    pub(super) fn stmt(&mut self, kind: StmtKind, span: SpanId) -> StmtId {
        self.db.note_steps("design statement", 1);
        self.stmts.push(Stmt {
            label: None,
            kind,
            span,
        });
        StmtId((self.stmts.len() - 1) as u32)
    }

    /// The signal GUARD that a guarded assignment in the region `region`
    /// reads (LRM 11.6); none where no signal of that name is visible, which
    /// is an error.
    fn guard_of(&mut self, region: hir::RegionId) -> R<Option<DeclKey>> {
        let scope = ScopeId {
            arena: Arena::Unit(self.body.unit()),
            region,
        };
        let name = Name::new("guard");
        let seen = resolve::resolve_name_query(self.db, self.project, scope, Pos::END, name);
        let (db, project) = (self.db, self.project);
        Ok(seen.candidates().into_iter().find_map(|d| match d {
            Def::Decl(k) if matches!(decl_denotes(db, project, &k), Denotes::Object(_)) => Some(k),
            _ => None,
        }))
    }

    /// The name of the signal GUARD.
    fn guard_name(&mut self, guard: Option<&DeclKey>, span: SpanId) -> R<ExprId> {
        let gap = match guard {
            Some(k) if !matches!(ty::decl_kind(self.db, k), Some(DeclKind::Alias { .. })) => {
                return Ok(self.object_name(k, span)?.expr);
            }
            Some(_) => Gap::Unsupported("is an alias, which is not lowered"),
            None => self.wrong(self.statement_of(span)?, Stop::Failed),
        };
        let u = self.unknown(gap, "the signal guard".into(), span);
        Ok(self.expr(Known::Unknown(u), ExprKind::Unknown(u), span))
    }

    pub(super) fn statement_of(&self, span: SpanId) -> R<HirStmt> {
        match self.places[span.index()] {
            Place::Label(_, s) | Place::Stmt(_, s) => Ok(s),
            _ => broken("a statement is at no statement"),
        }
    }

    /// The names of signals that a rule gives, each name once, and that of the
    /// signal GUARD where `guard` says so (LRM 10.2, 11.3, 11.6); then those of
    /// `also` that are not among these, nor a part of a whole signal that is.
    pub(super) fn sensitive(
        &mut self,
        names: &[Lsp],
        guard: Option<&Option<DeclKey>>,
        also: &Also,
        span: SpanId,
    ) -> R<(Vec<ExprId>, Vec<ExprId>)> {
        let mut seen = FastSet::default();
        let mut out = Vec::with_capacity(names.len() + 1);
        self.waited(names, &mut seen, false, &mut out, span)?;
        if let Some(g) = guard {
            let before = self.mark();
            let e = self.guard_name(g.as_ref(), span)?;
            if self.key(e).is_none_or(|k| seen.insert(k)) {
                out.push(e);
            } else {
                self.undo(&before);
            }
        }
        let mut more = Vec::new();
        self.waited(&also.names, &mut seen, true, &mut more, span)?;
        let why = "has an index that may not be static";
        more.extend(self.more(also.unknown.as_ref(), why, span));
        Ok((out, more))
    }

    /// Add the names of `names` to `out` that are not in `seen`, nor a part of a
    /// whole signal in it where `parts` says so.
    fn waited(
        &mut self,
        names: &[Lsp],
        seen: &mut FastSet<Vec<Key>>,
        parts: bool,
        out: &mut Vec<ExprId>,
        span: SpanId,
    ) -> R<()> {
        for l in names {
            let before = self.mark();
            let at = self.at_expr(l.arena, l.expr, span);
            // In a callee what it declares is there.
            let entered = match (l.local || l.site.is_some()) && !self.is_inside() {
                true => {
                    let site = l.site.as_ref().and_then(|i| self.subst(&i.container));
                    self.replay()?.enter_body(l, site)
                }
                false => None,
            };
            if entered.is_none() && l.site.is_some() {
                let why = "is of a package instance that is not followed here";
                out.extend(self.more(Some(l), why, span));
                continue;
            }
            let e = self.tree(l.arena, l.expr, None, "a name of the sensitivity list", at)?;
            if let Some(outer) = entered {
                self.replay()?.leave_body(outer);
            }
            let is_new = self.key(e).is_none_or(|k| {
                let whole = |k: &[Key]| matches!(k, [o] if seen.contains(std::slice::from_ref(o)));
                !(parts && whole(&k[k.len() - 1..])) && seen.insert(k)
            });
            if is_new {
                out.push(e);
            } else {
                self.undo(&before);
            }
        }
        Ok(())
    }

    /// The object and the part of it that the name `e` denotes, from the
    /// outermost part on; none for what is no such name.
    fn key(&self, mut e: ExprId) -> Option<Vec<Key>> {
        let mut out = Vec::new();
        loop {
            let x = &self.exprs[e.index()];
            e = match &x.kind {
                ExprKind::Object(o) => {
                    out.push(Key::Object(*o));
                    return Some(out);
                }
                ExprKind::Global(g) => {
                    out.push(Key::Global(*g));
                    return Some(out);
                }
                ExprKind::Index { prefix, indexes } => {
                    for i in indexes {
                        let ExprKind::Value(Value::Integer(i)) = &self.exprs[i.index()].kind else {
                            return None;
                        };
                        out.push(Key::Index(*i));
                    }
                    *prefix
                }
                ExprKind::Slice {
                    prefix,
                    range: Bounds::Static(r),
                } => {
                    out.push(Key::Slice(*r));
                    *prefix
                }
                ExprKind::Field { prefix, field } => {
                    out.push(Key::Field(*field));
                    *prefix
                }
                ExprKind::Convert(p) => {
                    out.push(Key::View(*x.ty.known()?));
                    *p
                }
                _ => return None,
            };
        }
    }

    /// The statement transform of the signal assignment `s` (LRM 10.5,
    /// 11.6), guarded by `guard` if it is a guarded one.
    pub(super) fn assignment(
        &mut self,
        kind: &Source,
        s: HirStmt,
        guard: Option<Option<DeclKey>>,
        span: SpanId,
    ) -> R<StmtId> {
        let Source::SignalAssign {
            target,
            delay,
            value,
            ..
        } = kind
        else {
            return broken("a process is of no signal assignment");
        };
        if !self.is_assignable(*target, ObjClass::Signal)? {
            let gap = self.wrong(s, Stop::Failed);
            return Ok(self.unknown_statement(gap, "what the assignment does", span));
        }
        let disconnected = match guard {
            Some(_) => self.disconnected(*target)?,
            None => Ok(Disconnect::Never),
        };
        let disconnected = match disconnected {
            Ok(d) => d,
            Err(gap) => {
                let what = "what the assignment does while its guard is false";
                return Ok(self.unknown_statement(gap, what, span));
            }
        };
        let form = Form::of_waveforms(value);
        let choices = match self.form_choices(&form, span)? {
            Ok(c) => c,
            Err(u) => return Ok(self.stmt(StmtKind::Unknown(u), span)),
        };
        let condition = match &guard {
            Some(g) => Some(self.guard_name(g.as_ref(), span)?),
            None => None,
        };
        let into = self.target(*target, span)?;
        let to = Assigned {
            target: into,
            sub: self.target_sub(*target, into)?,
            how: How::Signal(match delay {
                Some(hir::Delay::Transport) => Delay::Transport,
                None | Some(hir::Delay::Inertial { reject: None }) => {
                    Delay::Inertial { reject: None }
                }
                Some(hir::Delay::Inertial { reject: Some(t) }) => Delay::Inertial {
                    reject: Some(self.actual(*t, None, None, "the pulse rejection limit")?),
                },
            }),
            span,
        };
        let transform = self.form(&to, &form, choices)?;
        let Some(condition) = condition else {
            return Ok(transform);
        };
        let otherwise = match disconnected {
            Disconnect::Never => Vec::new(),
            Disconnect::After(time) => {
                let after = match time {
                    Some((arena, x)) => {
                        let at = self.at_expr(arena, x, span);
                        Some(self.value_expr(arena, x, None, None, "the disconnection time", at)?)
                    }
                    None => None,
                };
                let kind = StmtKind::SignalAssign {
                    target: to.target,
                    delay: Delay::Inertial { reject: None },
                    waveform: vec![WaveformElement { value: None, after }],
                };
                vec![self.stmt(kind, span)]
            }
        };
        let branches = vec![Branch {
            condition,
            body: vec![transform],
        }];
        Ok(self.stmt(
            StmtKind::If {
                branches,
                otherwise,
            },
            span,
        ))
    }

    /// How the drivers of the target `x` of a guarded assignment are
    /// disconnected while the guard is false (LRM 11.6): as the disconnection
    /// specification for the signal says, which stands in the declarative part
    /// that declares it, and at once without one (LRM 7.4).
    fn disconnected(&mut self, x: Hir) -> R<Result<Disconnect, Gap>> {
        let (db, project) = (self.db, self.project);
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        // The signals of an aggregate are all guarded or none is.
        let (names, aggregate): (Vec<Hir>, bool) = match ev.expr_of(x) {
            HirExpr::Aggregate(list) => (list.iter().map(|a| a.value).collect(), true),
            _ => (vec![x], false),
        };
        let mut keys = Vec::with_capacity(names.len());
        let mut unguarded = false;
        for &name in &names {
            let external = self.external_key(arena, name)?;
            if let Some(DeclKind::Signal(hir::SignalKind::Register | hir::SignalKind::Bus)) =
                external.and_then(|k| ty::decl_kind(db, &k))
            {
                return Ok(Err(Gap::Unsupported(
                    "is not lowered where the target is an external name of a guarded signal",
                )));
            }
        }
        let ev = self.replay()?.ev(arena);
        for name in names {
            let (root, _) = ev.parts(name);
            match ev.seen_decl(root) {
                Some(k) if matches!(decl_denotes(db, project, &k), Denotes::Object(o) if o.guarded) =>
                {
                    keys.push(k);
                }
                _ => unguarded = true,
            }
        }
        if unguarded {
            // One of both kinds is neither (LRM 11.6).
            return Ok(match keys.is_empty() {
                true => Ok(Disconnect::Never),
                false => Err(Gap::Read {
                    at: vec![(arena, Loc::Expr(x))],
                    around: None,
                    stop: Stop::Failed,
                    limit: None,
                }),
            });
        }
        let mut time = None;
        for key in keys {
            time = match self.disconnection(&key)? {
                Ok(Some(_)) if aggregate => {
                    return Ok(Err(Gap::Unsupported(
                        "is not lowered where the target is an aggregate and a disconnection \
                         specification gives the delay",
                    )));
                }
                Ok(t) => t,
                Err(gap) => return Ok(Err(gap)),
            };
        }
        Ok(Ok(Disconnect::After(time)))
    }

    /// The time a disconnection specification gives for the guarded signal
    /// `key`, if there is one for it.
    fn disconnection(&mut self, key: &DeclKey) -> R<Result<Option<(Arena, Hir)>, Gap>> {
        let (db, project) = (self.db, self.project);
        let kind = ty::decl_kind(db, key);
        if matches!(kind, Some(DeclKind::Alias { .. })) {
            return Ok(Err(Gap::Unsupported(
                "is not lowered where the target is an alias of a guarded signal",
            )));
        }
        let unclear = Gap::Unsupported(
            "is not lowered where it is not known which disconnection specification gives the delay",
        );
        let unit = key.arena.unit();
        let source = self.source(Arena::Unit(unit));
        let id = match key.instance {
            None if matches!(key.arena, Arena::Unit(_)) => source.table.find(key),
            _ => None,
        };
        let Some(id) = id else {
            let decls = &source.tree().decls;
            return Ok(
                match decls.iter().any(|d| d.kind == DeclKind::Disconnection) {
                    true => Err(unclear),
                    false => Ok(None),
                },
            );
        };
        let region = source.table.at[id.0 as usize].0;
        let listed = self.disconnections(unit, region)?;
        // One in the architecture for a port of the entity is illegal (LRM 7.4).
        let misplaced = unit != self.arch
            && self
                .disconnections(self.arch, hir::ItemTree::ROOT)?
                .named
                .contains_key(key);
        if listed.unclear || misplaced {
            return Ok(Err(unclear));
        }
        let mark = match source.data().get(id.0 as usize) {
            Some(DeclData::Object { subtype, .. }) => Some(*subtype),
            _ => None,
        };
        let ev = self.replay()?.ev(key.arena);
        let mark = mark.and_then(|s| match ev.expr_of(s) {
            HirExpr::Subtype(s) => ev.seen_decl(s.mark),
            _ => ev.seen_decl(s),
        });
        let mark = mark.map(|m| type_mark(db, project, m));
        let time = match (listed.named.get(key), mark) {
            (Some(Some((m, time))), Some(mark))
                if ev.seen_decl(*m).map(|m| type_mark(db, project, m)) == Some(mark.clone()) =>
            {
                Some(*time)
            }
            (None, Some(mark)) => listed.rest.get(&mark).copied(),
            (None, None) if listed.rest.is_empty() => None,
            _ => return Ok(Err(unclear)),
        };
        Ok(Ok(time.map(|t| (key.arena, t))))
    }

    /// The disconnection specifications of the region `region` of `unit`.
    fn disconnections(&mut self, unit: UnitSource, region: hir::RegionId) -> R<Rc<Disconnections>> {
        if let Some(d) = self.disconnections.get(&(unit, region)) {
            return Ok(d.clone());
        }
        let (db, project) = (self.db, self.project);
        let source = self.source(Arena::Unit(unit));
        let ev = self.replay()?.ev(Arena::Unit(unit));
        let mut out = Disconnections::default();
        for e in &source.tree().region(region).entries {
            let EntryKind::Decl(d) = e.kind else {
                continue;
            };
            let Some(DeclData::Disconnection {
                signals,
                mark,
                after,
            }) = source.data().get(d.0 as usize)
            else {
                continue;
            };
            match (signals, ev.seen_decl(*mark)) {
                (hir::Signals::List(list), _) => {
                    for &s in list {
                        // Typing does not take the names of a signal list.
                        let mut root = s;
                        loop {
                            root = match ev.expr_of(root) {
                                HirExpr::Apply { prefix, .. } => prefix,
                                HirExpr::Selected { prefix, .. }
                                    if ev.seen_decl(root).is_none() =>
                                {
                                    prefix
                                }
                                _ => break,
                            };
                        }
                        let Some(key) = ev.seen_decl(root) else {
                            out.unclear = true;
                            continue;
                        };
                        let time = (root == s).then_some((*mark, *after));
                        let known = out.named.entry(key).or_insert(time);
                        if *known != time {
                            *known = None;
                        }
                    }
                }
                (_, Some(mark)) => {
                    let mark = type_mark(db, project, mark);
                    out.unclear |= out.rest.insert(mark, *after).is_some();
                }
                (_, None) => out.unclear = true,
            }
        }
        let out = Rc::new(out);
        self.disconnections.insert((unit, region), out.clone());
        Ok(out)
    }

    /// The subtype of the object the target `x` names, also of an element
    /// whose index is not static, and of a slice; none for an aggregate. The
    /// index range of a slice is that of `target`, which `x` stands for, and is
    /// left open where that has a bound that is not static.
    pub(super) fn target_sub(&mut self, x: Hir, target: ExprId) -> R<Option<Sub>> {
        let arena = self.statement_arena();
        let mut sub = self.object_sub(arena, x)?;
        if sub.is_err() {
            let (root, links) = self.steps(arena, x)?;
            sub = self.replay()?.ev(arena).actual_sub(root);
            for l in links {
                sub = self.prefix_sub(arena, l, sub)?;
                let via = self.replay()?.ev(arena).seen_via(l);
                sub = match (via, &sub) {
                    (Some(Via::Dereference), _) => continue,
                    (Some(Via::Index), Ok(Some(Sub::Array(a)))) => Ok(Some(a.element.clone())),
                    (Some(Via::Element(n)), Ok(Some(Sub::Record(r)))) => {
                        Ok(r.field(&n).map(|i| r.fields[i].1.clone()))
                    }
                    // Its elements have a subtype, also where its bounds have no
                    // value.
                    (Some(Via::Slice), Ok(Some(Sub::Array(a)))) => {
                        let mut a = ArraySub::clone(a);
                        a.name = None;
                        a.bounds = None;
                        Ok(Some(Sub::Array(Arc::new(a))))
                    }
                    _ => Ok(None),
                };
            }
        }
        self.replay()?.ev(arena).take_issues();
        let sub = sub.ok().flatten();
        // A slice with static bounds has them also where it is one of a slice
        // whose bounds are not.
        Ok(
            match (sub, self.array_type(&self.exprs[target.index()].ty)) {
                (Some(Sub::Array(a)), Some(IndexRange::Static(r)))
                    if a.bounds.is_none() && a.index.len() == 1 =>
                {
                    Some(Sub::constrained(&a, vec![bounds(&r)]))
                }
                (sub, _) => sub,
            },
        )
    }

    /// The elements of a waveform. `unaffected` has none, for it leaves the
    /// drivers alone (LRM 10.5.2.1).
    pub(super) fn waveform(&mut self, to: &Assigned, w: &Waveform) -> R<Vec<WaveformElement>> {
        let mut waveform = Vec::new();
        if let Waveform::Elements(list) = w {
            let arena = self.statement_arena();
            for (v, t) in list {
                let written = self.replay()?.ev(arena).expr_of(*v);
                waveform.push(WaveformElement {
                    value: match written {
                        HirExpr::Literal(hir::Literal::Null) => None,
                        _ => Some(self.assigned(to, *v)?),
                    },
                    after: match t {
                        Some(t) => Some(self.actual(*t, None, None, "the delay")?),
                        None => None,
                    },
                });
            }
        }
        Ok(waveform)
    }

    /// The value `x` assigned, converted to the subtype of the target.
    pub(super) fn assigned(&mut self, to: &Assigned, x: Hir) -> R<ExprId> {
        let ty = self.exprs[to.target.index()].ty;
        let before = self.mark();
        let e = self.converted_to(ty, to.sub.as_ref(), x, "the value assigned", to.span)?;
        self.directed(&before, to.target, e);
        Ok(e)
    }

    /// The value of `x` converted to the subtype `ty`, which is `sub` where
    /// that is known (LRM 10.6.2.1, 10.13).
    pub(super) fn converted_to(
        &mut self,
        ty: Known<TypeId>,
        sub: Option<&Sub>,
        x: Hir,
        what: &str,
        span: SpanId,
    ) -> R<ExprId> {
        let arena = self.statement_arena();
        let ev = self.replay()?.ev(arena);
        let mut written = ev.expr_of(x);
        while let HirExpr::Paren(y) = written {
            written = ev.expr_of(y);
        }
        let open = self.is_open(ty);
        let e = match written {
            // The index range is that of the target, which only the design
            // gives when it runs.
            HirExpr::Aggregate(_) if open => {
                let at = self.at_expr(arena, x, span);
                self.tree(arena, x, sub, what, at)?
            }
            _ => self.actual(x, None, sub, what)?,
        };
        // The subtype conversion of an array (LRM 9.3.6).
        match (ty, self.exprs[e.index()].ty) {
            (Known::Known(a), Known::Known(b)) if self.differ(a, b) => {}
            _ => return Ok(e),
        }
        let span = self.exprs[e.index()].span;
        Ok(self.expr(ty, ExprKind::Convert(e), span))
    }

    /// Whether an array subtype has an index range that is not static.
    pub(super) fn is_open(&self, t: Known<TypeId>) -> bool {
        let Known::Known(t) = t else {
            return false;
        };
        let fixed = |i: &Index| matches!(i.range, IndexRange::Static(_));
        match &self.types[t.index()].kind {
            TypeKind::Array { indexes, .. } => !indexes.iter().all(fixed),
            _ => false,
        }
    }

    /// Whether the array or record subtype `a` has a static index range,
    /// also in one of its elements, that the subtype `b` of the same type has
    /// not (LRM 9.3.6). The answer is kept, for a type can have many
    /// elements and many assignments.
    fn differ(&mut self, a: TypeId, b: TypeId) -> bool {
        if a == b {
            return false;
        }
        if let Some(&d) = self.differ.get(&(a, b)) {
            return d;
        }
        let mut seen = FastSet::default();
        let mut todo = vec![(a, b)];
        let mut found = false;
        while let Some((a, b)) = todo.pop() {
            if a == b || !seen.insert((a, b)) {
                continue;
            }
            match (&self.types[a.index()].kind, &self.types[b.index()].kind) {
                (
                    TypeKind::Array {
                        indexes: i,
                        element: x,
                    },
                    TypeKind::Array {
                        indexes: j,
                        element: y,
                    },
                ) => {
                    let other = |(i, j): (&Index, &Index)| {
                        matches!(i.range, IndexRange::Static(_)) && i.range != j.range
                    };
                    if i.iter().zip(j).any(other) {
                        found = true;
                        break;
                    }
                    todo.push((*x, *y));
                }
                (TypeKind::Record { fields: x }, TypeKind::Record { fields: y }) => {
                    todo.extend(x.iter().zip(y).map(|(x, y)| (x.ty, y.ty)));
                }
                _ => {}
            }
        }
        self.differ.insert((a, b), found);
        found
    }
}
