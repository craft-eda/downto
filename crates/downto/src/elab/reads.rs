//! The signals that the subprograms a process is a parent of read, for the
//! sensitivity set of `all` (LRM 1076-2008 4.3, 11.3).
//!
//! A process is a parent of each subprogram that it calls, and of those that
//! these call in turn. The rule of 11.3 is applied to the statements of each,
//! without the formal signal parameters of the subprogram and its parents.
//! What a body calls is [`crate::validate::body_calls`]. One query per
//! subprogram body keeps what the body adds itself; the set of a process
//! follows the calls from there, each body once.
use super::process::{Analyser, Lsp, in_order};
use crate::base::{FastMap, FastSet};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{BodyId, BodyKey};
use crate::index::FileAstId;
use crate::resolve::{Arena, DeclKey};
use crate::validate::{Call, is_generic};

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
    calls: &[Call],
    names: &mut Vec<Read>,
) -> Option<Lsp> {
    let calls = &bodies(calls);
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

/// The bodies that `calls` execute, each where it is first.
fn bodies(calls: &[Call]) -> Vec<BodyId> {
    let mut seen: FastSet<BodyId> = FastSet::default();
    let bodies = calls.iter().map(|c| c.body);
    bodies.filter(|b| seen.insert(*b)).collect()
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
    let calls = crate::validate::body_calls(db, project, id);
    let mut out = Reads {
        names: Vec::new(),
        calls: bodies(&calls.calls),
        unknown: calls.unknown.map(|(arena, expr)| Lsp::at(arena, expr)),
    };
    out.unknown = out.unknown.or(an.unknown.take());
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
    /// By alias that a subprogram declares, its target or that of one it
    /// names where that is no static name, as its longest static prefix.
    moving: FastMap<Lsp, Option<Lsp>>,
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
            let next = match next {
                // A part of an alias is one of what that denotes, whose
                // longest static prefix it has where the call decides it.
                None => match self.moving(an, &name) {
                    Some(target) => {
                        passed.push(std::mem::replace(&mut name, target));
                        continue;
                    }
                    None => None,
                },
                next => next,
            };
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
    /// The evaluator of the body that `name` is in, where `an` is not.
    fn of<'x>(&'x mut self, an: &'x mut Analyser<'a>, arena: Arena) -> &'x mut Analyser<'a> {
        if arena == an.arena {
            return an;
        }
        let (db, project) = (an.db, an.project);
        let new = || Analyser::new(db, project, arena);
        self.around.entry(arena).or_insert_with(new)
    }

    /// For a part of an alias that a subprogram declares, the longest static
    /// prefix of the target of that, or of an alias it goes by, where the
    /// target is no static name (LRM 8.1).
    fn moving(&mut self, an: &mut Analyser<'a>, name: &Lsp) -> Option<Lsp> {
        let mut passed: FastSet<Lsp> = FastSet::default();
        let mut name = name.clone();
        let end = loop {
            let at = self.of(an, name.arena);
            let root = at.root_of(&name);
            if passed.contains(&root) {
                break None;
            }
            let target = at.local_alias(&root);
            let Some((arena, target)) = target.filter(|(a, _)| is_subprogram(*a)) else {
                break None;
            };
            if let Some(end) = self.moving.get(&root) {
                break end.clone();
            }
            passed.insert(root);
            let Some(prefix) = self.of(an, arena).lsp(target) else {
                break None;
            };
            if prefix.expr != target {
                break Some(prefix);
            }
            name = prefix;
        };
        self.moving
            .extend(passed.into_iter().map(|l| (l, end.clone())));
        end
    }
}

fn is_subprogram(arena: Arena) -> bool {
    matches!(arena, Arena::Body(BodyId::Subprogram(..)))
}
