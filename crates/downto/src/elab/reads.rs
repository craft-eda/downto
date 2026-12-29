//! The signals that the subprograms a process is a parent of read, for the
//! sensitivity set of `all` (LRM 1076-2008 4.3, 11.3).
//!
//! A process is a parent of each subprogram that it calls, and of those that
//! these call in turn. The rule of 11.3 is applied to the statements of each,
//! without the formal signal parameters of the subprogram and its parents. A
//! call counts for the innermost process or subprogram around it, and one in
//! the default expression of a parameter for the subprogram that has the
//! parameter. One query per subprogram body keeps what the body reads itself
//! and what it calls; the set of a process follows the calls from there, each
//! body once.
//!
//! A pure function adds nothing, whether its body is known or not: neither it
//! nor a subprogram it is a parent of may refer to a signal declared outside
//! (4.3), and a formal generic subprogram that is pure has no impure actual
//! (6.5.7.2). Nor do the bundled packages, which declare no signals.
use super::process::{Analyser, Lsp, in_order};
use crate::base::FastMap;
use crate::base::FastSet;
use crate::db::{Db, Origin, Project, SourceFile};
use crate::hir::{
    self, BodyId, BodyKey, DeclData, DeclKind, Expr, ExprId, ItemTree, ListKind, Purity,
    SubprogramForm,
};
use crate::index::FileAstId;
use crate::infer::{Fact, Inferred, Via};
use crate::resolve::{Arena, DeclKey, Def, Res};
use crate::ty::{self, AliasTy, DeclTy, Overload};
use std::ops::RangeInclusive;

/// A name in a sensitivity set, and the signal it names as a whole, if it is
/// the name of one: one entry of the set does for all such names.
pub(super) type Read = (Lsp, Option<DeclKey>);

/// What a process or the body of a subprogram reads and calls itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Reads {
    /// The signals its statements add to the set, in the order of the text.
    pub names: Vec<Read>,
    /// The bodies it calls that can read a signal, in the order of the calls.
    pub calls: Vec<BodyId>,
    /// The first place where what it adds is not known.
    pub unknown: Option<Lsp>,
}

/// What a call adds, through any number of calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Reached {
    pub names: Vec<Read>,
    pub unknown: Option<Lsp>,
}

/// How many calls a process can have for what each adds to be found for each
/// and kept, so that processes that call the same subprogram share it. The
/// calls of a process with more are followed together, since those of one can
/// be most of those of the next.
const KEPT: usize = 8;

/// The signals that the subprograms add that `calls` are the bodies of, and
/// those they call, depth first in the order of the calls, and the first
/// place where these are not known.
pub(super) fn called(
    db: &dyn Db,
    project: Project,
    calls: &[BodyId],
    names: &mut Vec<Read>,
) -> Option<Lsp> {
    if calls.len() > KEPT {
        let all = follow(db, project, calls);
        names.extend(all.names);
        return all.unknown;
    }
    let mut unknown = None;
    for b in calls {
        if let (file, ast, Some(key)) = crate::infer::split(Arena::Body(*b)) {
            let one = reached_query(db, project, file, ast, key);
            names.extend(one.names.iter().cloned());
            unknown = unknown.or_else(|| one.unknown.clone());
        }
    }
    unknown
}

/// What a call of the subprogram body `key` adds.
#[salsa::tracked(returns(ref))]
pub fn reached_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Reached {
    match crate::infer::join(file, unit_ast, Some(key)) {
        Arena::Body(id) => follow(db, project, &[id]),
        Arena::Unit(_) => Reached::default(),
    }
}

/// What the calls of the bodies `calls` add, each body once.
fn follow(db: &dyn Db, project: Project, calls: &[BodyId]) -> Reached {
    let mut out = Reached::default();
    let mut seen: FastSet<BodyId> = FastSet::default();
    let mut todo: Vec<BodyId> = calls.iter().rev().copied().collect();
    while let Some(b) = todo.pop() {
        if !seen.insert(b) {
            continue;
        }
        let (file, ast, Some(key)) = crate::infer::split(Arena::Body(b)) else {
            continue;
        };
        let reads = reads_query(db, project, file, ast, key);
        db.note_steps("sensitivity of calls", 1 + reads.calls.len());
        out.names.extend(reads.names.iter().cloned());
        out.unknown = out.unknown.or_else(|| reads.unknown.clone());
        todo.extend(reads.calls.iter().rev().filter(|c| !seen.contains(c)));
    }
    out.names = once(out.names);
    out
}

/// Each name once, where it is first.
pub(super) fn once(names: Vec<Read>) -> Vec<Read> {
    let (mut objects, mut parts) = (FastSet::default(), FastSet::default());
    let mut names = names;
    names.retain(|(l, object)| match object {
        Some(k) => objects.insert(k.clone()),
        None => parts.insert(l.clone()),
    });
    names
}

/// What the subprogram body `key` reads and calls itself.
#[salsa::tracked(returns(ref))]
pub fn reads_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Reads {
    db.note_execution("subprogram_reads");
    let arena = crate::infer::join(file, unit_ast, Some(key));
    let Arena::Body(id) = arena else {
        return Reads::default();
    };
    let mut an = Analyser::new(db, project, arena);
    an.skip_parameters = true;
    let mut names = Vec::new();
    for st in an.body.clone().stmts.iter() {
        an.all_rule(&st.kind, &mut names);
    }
    db.note_steps("process shape", an.body.stmts.len());
    let mut out = defaults(db, project, id, own_calls(&an));
    in_order(&mut names);
    let generic = !names.is_empty() && is_generic(db, project, id);
    let mut aliases = Aliases::default();
    for (_, name) in names {
        let (name, same) = aliases.follow(&mut an, name, generic);
        if same {
            out.names.push(name);
        } else {
            out.unknown.get_or_insert(name.0);
        }
    }
    out
}

/// What the aliases that processes and subprograms declare stand for.
#[derive(Default)]
struct Aliases<'a> {
    /// The bodies around the one the names are of that declare aliases.
    around: FastMap<Arena, Analyser<'a>>,
    /// The targets followed, with what they end at.
    ends: FastMap<Lsp, (Read, bool)>,
}

impl<'a> Aliases<'a> {
    /// The name that `name` of the body of `an` is one for, which can be named
    /// outside the subprogram, and whether it is the same in all instances if
    /// the body is `generic`. An alias denotes what its target does (LRM
    /// 6.6.2).
    fn follow(&mut self, an: &mut Analyser<'a>, mut name: Lsp, generic: bool) -> (Read, bool) {
        let mut passed: Vec<Lsp> = Vec::new();
        let mut seen: FastSet<Lsp> = FastSet::default();
        let (db, project, own) = (an.db, an.project, an.arena);
        let end = loop {
            if let Some(end) = self.ends.get(&name) {
                break end.clone();
            }
            let at = if name.arena == own {
                &mut *an
            } else {
                let new = || Analyser::new(db, project, name.arena);
                self.around.entry(name.arena).or_insert_with(new)
            };
            let next = at.local_alias(&name);
            // An alias of itself is reported where it is declared.
            let next = next.filter(|_| seen.insert(name.clone()));
            let next = next.and_then(|(arena, target)| {
                if arena == own {
                    return an.lsp(target);
                }
                let new = || Analyser::new(db, project, arena);
                self.around.entry(arena).or_insert_with(new).lsp(target)
            });
            let Some(next) = next else {
                let at = self.around.get(&name.arena).unwrap_or(an);
                let same = !generic || at.is_same_in_instances(&name);
                let object = at.object(&name);
                break ((name, object), same);
            };
            passed.push(std::mem::replace(&mut name, next));
        };
        self.ends
            .extend(passed.into_iter().map(|l| (l, end.clone())));
        end
    }
}

/// What the expressions of the body of `an` call.
pub(super) fn own_calls(an: &Analyser<'_>) -> Reads {
    // The default expressions of the parameters of the subprograms the body
    // declares are of these.
    let decls = an.body.locals.decls.iter().zip(&an.body.decl_data);
    let mut skipped = decls.filter_map(|(d, x)| default_of(&d.kind, x)).peekable();
    let mut calls = Calls::of(an);
    for e in 0..an.body.exprs.len() as u32 {
        while skipped.next_if(|r| *r.end() < e).is_some() {}
        if skipped.peek().is_none_or(|r| !r.contains(&e)) {
            calls.add(ExprId(e));
        }
    }
    calls.out
}

/// The expressions of the default of a parameter of a subprogram, which
/// follow those of its subtype.
fn default_of(kind: &DeclKind, data: &DeclData) -> Option<RangeInclusive<u32>> {
    match (kind, data) {
        (
            DeclKind::InterfaceObject {
                list: ListKind::Parameter,
                ..
            },
            DeclData::Object {
                subtype,
                init: Some(x),
            },
        ) => Some(subtype.0 + 1..=x.0),
        _ => None,
    }
}

/// Add the calls in the defaults of the parameters of the subprogram whose
/// body is `id` to `out`.
fn defaults(db: &dyn Db, project: Project, id: BodyId, out: Reads) -> Reads {
    let scope = hir::body_scope(db, id);
    let Some(d) = scope.decl else { return out };
    let (unit, body);
    let (arena, tree): (_, &ItemTree) = match scope.parent {
        None => {
            unit = hir::item_tree(db, id.unit());
            (Arena::Unit(id.unit()), &unit)
        }
        Some(b) => {
            body = hir::body(db, b);
            (Arena::Body(b), &body.locals)
        }
    };
    let mut parameters = tree.parameters(d);
    parameters.retain(|p| {
        let kind = &tree.decl(*p).kind;
        matches!(kind, DeclKind::InterfaceObject { default: true, .. })
    });
    if parameters.is_empty() {
        return out;
    }
    let (exprs, body);
    let (data, exprs) = match arena {
        Arena::Unit(u) => {
            exprs = hir::decl_exprs(db, u);
            (&exprs.decls, &exprs.exprs[..])
        }
        Arena::Body(b) => {
            body = hir::body(db, b);
            (&body.decl_data, &body.exprs[..])
        }
    };
    let mut calls = Calls {
        db,
        exprs,
        project,
        arena,
        facts: &crate::infer::infer_arena(db, project, arena),
        res: &crate::infer::resolution(db, project, arena),
        seen: out.calls.iter().copied().collect(),
        out,
    };
    // Parameters declared together have one default.
    let mut next = 0;
    for p in parameters {
        let Some(range) = default_of(&tree.decl(p).kind, &data[p.0 as usize]) else {
            continue;
        };
        for e in next.max(*range.start())..=*range.end() {
            calls.add(ExprId(e));
        }
        next = range.end() + 1;
    }
    calls.out
}

/// The calls of expressions of an arena.
struct Calls<'n> {
    db: &'n dyn Db,
    exprs: &'n [Expr],
    project: Project,
    arena: Arena,
    facts: &'n Inferred,
    res: &'n FastMap<ExprId, Res>,
    seen: FastSet<BodyId>,
    out: Reads,
}

/// What a call adds to the set besides its actuals.
enum Callee {
    /// Nothing.
    None,
    /// What this body reads.
    Body(BodyId),
    Unknown,
}

impl<'n> Calls<'n> {
    fn of(an: &'n Analyser<'_>) -> Self {
        Self {
            db: an.db,
            exprs: &an.body.exprs,
            project: an.project,
            arena: an.arena,
            facts: &an.facts,
            res: &an.res,
            seen: FastSet::default(),
            out: Reads::default(),
        }
    }

    /// Add what the expression `e` calls, if it is a call.
    fn add(&mut self, e: ExprId) {
        let x = &self.exprs[e.0 as usize];
        match self.facts.facts.get(e.0 as usize) {
            Some(Fact::Typed(t)) => {
                if let Via::Overload(Overload::Decl(k)) = &t.via {
                    self.push(e, self.callee(k));
                }
            }
            Some(Fact::Deferred(_) | Fact::Error) => self.push(e, self.untyped(x, e)),
            _ => {}
        }
        // The conversion functions in the formal parts of the association
        // elements (6.5.7.1), which typing gives no fact.
        if let Expr::Apply { args, .. } = x {
            for f in args.iter().filter_map(|a| a.formal) {
                if let Expr::Apply { prefix, .. } = &self.exprs[f.0 as usize]
                    && matches!(self.facts.facts.get(f.0 as usize), Some(Fact::None) | None)
                {
                    self.push(f, self.named(*prefix));
                }
            }
        }
    }

    fn push(&mut self, e: ExprId, callee: Callee) {
        match callee {
            Callee::None => {}
            Callee::Body(b) => {
                if self.seen.insert(b) {
                    self.out.calls.push(b);
                }
            }
            Callee::Unknown => {
                self.out.unknown.get_or_insert(Lsp {
                    arena: self.arena,
                    expr: e,
                });
            }
        }
    }

    /// What the expression `x`, which has no type, can call: what name
    /// resolution found, where that is one declaration.
    fn untyped(&self, x: &Expr, e: ExprId) -> Callee {
        let name = match x {
            Expr::Unary { .. } | Expr::Binary { .. } => return Callee::Unknown,
            Expr::Apply { prefix, .. } => *prefix,
            Expr::Name(_) | Expr::Selected { .. } => e,
            _ => return Callee::None,
        };
        self.named(name)
    }

    /// What a call can add that has the name `name`, which can be that of
    /// something else.
    fn named(&self, name: ExprId) -> Callee {
        let one = |d: &Def| match d {
            Def::Decl(k) => match kind_of(self.db, k) {
                Some(
                    DeclKind::Subprogram { .. }
                    | DeclKind::InterfaceSubprogram { .. }
                    | DeclKind::Alias { .. },
                ) => self.callee(k),
                _ => Callee::None,
            },
            _ => Callee::None,
        };
        match self.res.get(&name) {
            Some(Res::Def(d)) => one(d),
            Some(Res::PredefinedAttribute | Res::Formal(_)) => Callee::None,
            Some(Res::Overloaded(list)) if list.iter().all(|d| matches!(one(d), Callee::None)) => {
                Callee::None
            }
            _ => Callee::Unknown,
        }
    }

    /// The body a call of `k` executes, where it can read a signal.
    fn callee(&self, k: &DeclKey) -> Callee {
        let (db, project) = (self.db, self.project);
        let k = match called_subprogram(db, project, k) {
            Some(Overload::Decl(k)) => k,
            Some(Overload::Implicit(..)) => return Callee::None,
            None => return Callee::Unknown,
        };
        match kind_of(db, &k) {
            Some(DeclKind::EnumLiteral) => return Callee::None,
            Some(DeclKind::InterfaceSubprogram {
                function: true,
                impure: false,
                ..
            }) => return Callee::None,
            Some(DeclKind::Subprogram {
                function, purity, ..
            }) => {
                if function && purity != Some(Purity::Impure) {
                    return Callee::None;
                }
            }
            _ => return Callee::Unknown,
        }
        if matches!(k.arena.unit().file.origin(db), Origin::Bundled(_)) {
            return Callee::None;
        }
        if crate::infer::is_foreign(db, project, &k) {
            return Callee::Unknown;
        }
        match crate::ir::subprogram_body_query(db, project, k) {
            Some(b) => Callee::Body(b),
            None => Callee::Unknown,
        }
    }
}

/// The subprogram whose parameters and body a call of `k` has: what an alias
/// denotes, and what an instance is of (LRM 4.4, 6.6.3). None where that is
/// not known.
pub(super) fn called_subprogram(db: &dyn Db, project: Project, k: &DeclKey) -> Option<Overload> {
    let mut k = k.uninstantiated();
    let mut kind = kind_of(db, &k);
    if matches!(kind, Some(DeclKind::Alias { .. })) {
        match ty::decl_type(db, project, &k) {
            DeclTy::Alias(AliasTy::Subprogram {
                target: Overload::Decl(target),
                ..
            }) => k = target.uninstantiated(),
            DeclTy::Alias(AliasTy::Subprogram { target, .. }) => return Some(target),
            _ => return None,
        }
        kind = kind_of(db, &k);
    }
    // An instance is a parent where its uninstantiated subprogram is (4.3).
    if let Some(DeclKind::Subprogram {
        form: SubprogramForm::Instance,
        ..
    }) = kind
    {
        k = ty::instantiated_subprogram(db, project, &k)?;
    }
    Some(Overload::Decl(k))
}

fn kind_of(db: &dyn Db, k: &DeclKey) -> Option<DeclKind> {
    crate::resolve::decl_kind_query(db, k.arena.unit().file, k.uninstantiated())
}

/// Whether the subprogram body `id` is of an uninstantiated subprogram or
/// package, or in one: its names are those of no elaborated declaration.
fn is_generic(db: &dyn Db, project: Project, id: BodyId) -> bool {
    let mut at = Some(id);
    while let Some(b) = at {
        let scope = hir::body_scope(db, b);
        let arena = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let (file, ast, key) = crate::infer::split(arena);
        let table = crate::resolve::table_query(db, file, ast, key);
        let Some(k) = scope.decl.and_then(|d| table.key(d)) else {
            return false;
        };
        if matches!(
            kind_of(db, k),
            Some(DeclKind::Subprogram { generic: true, .. })
        ) || crate::eval::by_uninstantiated(db, project, k, &|_| false)
        {
            return true;
        }
        at = scope.parent;
    }
    false
}
