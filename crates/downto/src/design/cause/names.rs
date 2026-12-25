//! What the search for a cause asks of the names of a file, kept so that
//! each file is read once for all that a design does not know.
use crate::base::{FastMap, FileId};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{self, Expr, ExprId, SourceMap};
use crate::index::UnitSource;
use crate::resolve::{Arena, DeclKey, Def, Res, Site};
use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

/// What navigation does not tell of a name.
#[derive(Debug, Clone)]
pub enum Use {
    /// The declaration it denotes, seen through a package instance.
    Through(DeclKey),
    /// The name, in this unit, denotes nothing.
    Nothing(UnitSource),
}

/// The part of an expression that can stop evaluation in a way of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Construct {
    /// An attribute name with its prefix (LRM 8.6).
    Attribute,
    /// A subtype indication (LRM 6.3).
    Subtype,
    /// A range with its bounds (LRM 5.2.1).
    Range,
    /// A simple or selected name (LRM 8.2, 8.3).
    Name,
    /// An external name (LRM 8.7).
    External,
}

/// What an attribute name reads of the declaration its prefix names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    /// The subtype: the attribute is predefined (LRM 16.2).
    Subtype,
    /// Nothing: the value is that of an attribute specification (LRM 7.2).
    Specification,
}

/// The names and constructs of one file.
#[derive(Default)]
pub struct Names {
    /// Those seen through a package instance and those that denote nothing,
    /// in order of their places.
    uses: Vec<(usize, Use)>,
    /// The outermost constructs of each kind, which do not overlap, in order.
    constructs: [Vec<Range<usize>>; 5],
    /// The names the prefixes of attributes begin with, in order; none lies
    /// in another.
    prefixes: Vec<(Range<usize>, Reads)>,
}

impl Names {
    pub fn uses(&self, range: &Range<usize>) -> impl Iterator<Item = &(usize, Use)> {
        let from = self.uses.partition_point(|(at, _)| *at < range.start);
        let end = range.end;
        let list = self.uses[from..].iter();
        list.take_while(move |(at, _)| *at < end)
    }

    /// The parts of a range that constructs of this kind take up.
    pub fn constructs(
        &self,
        kind: Construct,
        range: &Range<usize>,
    ) -> impl Iterator<Item = Range<usize>> {
        let list = &self.constructs[kind as usize];
        let (start, end) = (range.start, range.end);
        let from = list.partition_point(|r| r.end <= start);
        let within = list[from..].iter().take_while(move |r| r.start < end);
        within.map(move |r| r.start.max(start)..r.end.min(end))
    }

    /// What the attribute name reads whose prefix begins with the name at
    /// `at`, if one does.
    pub fn prefix(&self, at: usize) -> Option<Reads> {
        let from = self.prefixes.partition_point(|(r, _)| r.end <= at);
        let (r, reads) = self.prefixes.get(from)?;
        (r.start <= at).then_some(*reads)
    }

    fn new(db: &dyn Db, project: Project, file: SourceFile) -> Self {
        let mut out = Self::default();
        for s in crate::index::file_units(db, file).units() {
            for arena in crate::infer::arenas(db, UnitSource { file, ast: s.ast }) {
                let map = match arena {
                    Arena::Unit(u) => {
                        let (e, map) = hir::decl_exprs_with_source_map(db, u);
                        out.expressions(&e.exprs, &map);
                        map
                    }
                    Arena::Body(b) => {
                        let (body, map) = hir::body_with_source_map(db, b);
                        out.expressions(&body.exprs, &map);
                        map
                    }
                };
                out.names(db, project, arena, &map);
            }
        }
        out.uses.sort_by_key(|(at, _)| *at);
        for list in &mut out.constructs {
            list.sort_by_key(|r| (r.start, std::cmp::Reverse(r.end)));
            let mut end = 0;
            list.retain(|r| {
                let outer = r.end > end;
                end = end.max(r.end);
                outer
            });
        }
        out.prefixes.sort_by_key(|(r, _)| (r.start, r.end));
        out
    }

    fn names(&mut self, db: &dyn Db, project: Project, arena: Arena, map: &SourceMap) {
        let narrowed = crate::ty::narrowed(db, project, arena);
        db.note_steps("names searched for causes", narrowed.uses.len());
        for u in &narrowed.uses {
            let what = match &u.res {
                Res::Def(Def::Decl(k)) => k.instance.is_some().then(|| Use::Through(k.clone())),
                Res::Unresolved => Some(Use::Nothing(arena.unit())),
                _ => None,
            };
            if let (Site::Expr(_, e), Some(what)) = (&u.site, what)
                && let Some((start, ..)) = map.expr_node(*e)
            {
                self.uses.push((start, what));
            }
        }
    }

    fn expressions(&mut self, exprs: &[Expr], map: &SourceMap) {
        let place = |x: ExprId| map.expr_node(x).map(|(start, end, _)| start..end);
        for (i, x) in exprs.iter().enumerate() {
            let kind = match x {
                Expr::Attribute {
                    prefix, designator, ..
                } => {
                    let reads = match designator {
                        Some(d) if !crate::resolve::predefined_attribute(d.as_str()) => {
                            Reads::Specification
                        }
                        _ => Reads::Subtype,
                    };
                    let first = first_name(exprs, *prefix).and_then(place);
                    self.prefixes.extend(first.map(|r| (r, reads)));
                    Construct::Attribute
                }
                Expr::Subtype(_) => Construct::Subtype,
                Expr::Range { .. } => Construct::Range,
                Expr::Name(_) | Expr::Selected { .. } => Construct::Name,
                Expr::External { .. } => Construct::External,
                _ => continue,
            };
            self.constructs[kind as usize].extend(place(ExprId(i as u32)));
        }
    }
}

/// The simple or expanded name that the name `x` begins with: that of an
/// object where elements and slices of it follow (LRM 8.1). None where an
/// attribute or external name comes first.
fn first_name(exprs: &[Expr], mut x: ExprId) -> Option<ExprId> {
    // The outermost of the selected names with nothing but names in them.
    let mut whole = None;
    loop {
        match exprs.get(x.0 as usize)? {
            Expr::Name(_) => return whole.or(Some(x)),
            Expr::Selected { prefix, .. } => {
                whole = whole.or(Some(x));
                x = *prefix;
            }
            Expr::Apply { prefix, .. } | Expr::Paren(prefix) => {
                whole = None;
                x = *prefix;
            }
            _ => return None,
        }
    }
}

/// The names of each file and the meanings of the names of each arena.
pub struct Index<'a> {
    pub db: &'a dyn Db,
    pub project: Project,
    files: RefCell<FastMap<FileId, Rc<Names>>>,
    meanings: RefCell<FastMap<Arena, Rc<FastMap<ExprId, Res>>>>,
}

impl<'a> Index<'a> {
    pub fn new(db: &'a dyn Db, project: Project) -> Self {
        Self {
            db,
            project,
            files: RefCell::default(),
            meanings: RefCell::default(),
        }
    }

    pub fn names(&self, file: SourceFile) -> Rc<Names> {
        let new = || Rc::new(Names::new(self.db, self.project, file));
        let mut files = self.files.borrow_mut();
        files.entry(file.id(self.db)).or_insert_with(new).clone()
    }

    /// What the name `x` denotes.
    pub fn meaning(&self, arena: Arena, x: ExprId) -> Option<Res> {
        let new = || {
            let narrowed = crate::ty::narrowed(self.db, self.project, arena);
            self.db
                .note_steps("names searched for causes", narrowed.uses.len());
            let mut out = FastMap::default();
            for u in &narrowed.uses {
                if let Site::Expr(a, x) = &u.site
                    && *a == arena
                {
                    out.entry(*x).or_insert_with(|| u.res.clone());
                }
            }
            Rc::new(out)
        };
        let mut meanings = self.meanings.borrow_mut();
        let of = meanings.entry(arena).or_insert_with(new);
        of.get(&x).cloned()
    }
}
