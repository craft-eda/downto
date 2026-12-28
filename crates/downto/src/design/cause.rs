//! The error behind something a design does not know.
//!
//! Evaluation says that it stopped, not which diagnostic says why. The
//! search starts at the declaration that is not known and follows the names
//! in it, as navigation resolves them, to the declarations it depends on,
//! nearest first: through the generics of a package instance to their
//! actuals. A name that is not visible because a context clause has an
//! error leads to that clause, and one that denotes nothing because packages
//! depend on each other to the error that says so.
//!
//! An error elsewhere in the statement or declaration is no cause (DS-12).
//! Where a map gives nothing because it has an error itself, that is looked
//! for where such an error is reported. An error elaboration reports for an
//! instance or block explains nothing in another one.
mod names;

use self::names::{Construct, Index, Reads, Use};
use super::lower::{Around, Gap, Given, Lack, Lowered, Origin, Within};
use super::{Files, RegionId};
use crate::base::strict::EARLY_READ;
use crate::base::{Diagnostic, FastMap, FastSet, FileId, Severity, Span};
use crate::db::{Db, Project, SourceFile};
use crate::eval::ops::code::{DEFERRED_EARLY, NOT_ELABORATED};
use crate::eval::{Loc, Stop, Why};
use crate::hir::{
    self, Actual, BodyId, DeclData, DeclKind, EntityAspect, Expr, ExprId, ItemTree, ObjectClass,
    RegionData, Src, StmtId, StmtKind,
};
use crate::index::code::DEPENDENCY_CYCLE;
use crate::index::{UnitKind, UnitSource};
use crate::infer::Fact;
use crate::nav::Target;
use crate::resolve::code::{MISSING_COMPLETION, WRONG_KIND};
use crate::resolve::{Arena, Container, DeclKey, Def, Instance, Res, Table};
use crate::ty;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

/// The diagnostics of a report that can explain why something is not known.
pub struct Causes<'a> {
    db: &'a dyn Db,
    project: Project,
    files: &'a BTreeMap<FileId, SourceFile>,
    errors: Sorted<'a>,
    /// The warnings that elaboration gives something no value (DT0470).
    stops: Sorted<'a>,
    /// The reports of a read before the declaration read is elaborated
    /// (DT0468, DT0917), at the read and at the call it is in.
    early: Sorted<'a>,
    /// The formals of the maps of an arena without an actual, with the
    /// errors that say so.
    missing: RefCell<FastMap<Arena, Rc<Missing>>>,
    /// The unit in question.
    unit: Unit<'a>,
    /// The paths a diagnostic of elaboration can have to be about the block
    /// or statement in question.
    paths: RefCell<Option<(Within, Rc<Paths>)>>,
    /// The formals of the statement looked at last.
    formals: RefCell<Option<(u32, Rc<Scope<'a>>)>>,
    /// The statement looked at last.
    statement: RefCell<Option<(StatementKey, Rc<Statement>)>>,
    index: Rc<Index<'a>>,
    /// Whether a diagnostic of an instance or block lay where the search
    /// looked: the result is then that of this instance alone.
    of_instance: Cell<bool>,
}

/// The errors that report a formal to have no actual, by code and message.
type Missing = FastMap<DeclKey, Vec<(&'static str, String)>>;

/// One instance of a unit.
#[derive(Clone, Default)]
pub struct Unit<'a> {
    lowered: Option<Arc<Lowered>>,
    /// The path of each block of the unit.
    blocks: Rc<[Path]>,
    /// The path of the block with the instance and of those around it in the
    /// unit there, the innermost first.
    above: Rc<[Path]>,
    /// Why the generics and ports it is not given are not: the reason lies
    /// in the units that instantiate it. Those of its block statements are
    /// among them.
    scope: Rc<Scope<'a>>,
    known: Rc<RefCell<Answers<'a>>>,
}

/// What the searches for things of a unit found.
type Answers<'a> = FastMap<Question, FastMap<Place, Answer<'a>>>;

/// The path of an instance or block as diagnostics of elaboration write it,
/// as a hash that grows with the path: paths written out would make the cost
/// of a deep hierarchy quadratic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Path(u128);

impl Path {
    /// The path written as `text` (FNV-1a of 128 bits).
    pub fn new(text: &str) -> Self {
        Self(0x6c62_272e_07bb_0142_62b8_2175_6295_c58d).then(text)
    }

    /// This path followed by `text`.
    fn then(self, text: &str) -> Self {
        let step = |h: u128, b: u8| {
            (h ^ u128::from(b)).wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b)
        };
        Self(text.bytes().fold(self.0, step))
    }
}

/// What a search looks for: why evaluation stopped, among the warnings or the
/// errors, for something within this block or statement of the unit; for any
/// of the unit where no diagnostic of an instance or block was on the way.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Question {
    stop: Stop,
    warnings: bool,
    within: Option<Within>,
}

/// What a search from a place on finds, kept for the searches after it: a
/// chain of declarations that are not known asks at each what it asked at the
/// one before, so the work would be quadratic otherwise.
#[derive(Clone, Copy)]
enum Answer<'a> {
    /// This diagnostic, so many steps away.
    Near(Found<'a>, u32),
    /// Nothing in what the place depends on, and this in the context clauses
    /// and package instances met there.
    Beyond(Option<Found<'a>>),
}

/// See [`Causes::paths`].
#[derive(Default)]
struct Paths {
    of: Vec<Path>,
    /// Messages of the blocks in question that are reported for another
    /// block of the same generate statement, with the path of that.
    repeated: Vec<(Path, &'static str, String)>,
    /// The blocks around the instance, the innermost first: elaboration binds
    /// the external names in the header of the unit there, and reports their
    /// errors for one of these.
    above: Rc<[Path]>,
}

/// The errors behind generics and ports without a value or subtype.
#[derive(Default)]
struct Scope<'a> {
    /// Each with why it stops what reads it.
    own: RefCell<FastMap<DeclKey, (Found<'a>, Stop)>>,
    around: Option<Rc<Self>>,
}

impl<'a> Scope<'a> {
    fn within(around: &Rc<Self>) -> Rc<Self> {
        Rc::new(Self {
            own: RefCell::default(),
            around: Some(around.clone()),
        })
    }

    fn get(&self, k: &DeclKey) -> Option<Found<'a>> {
        self.entry(k).map(|(d, _)| d)
    }

    fn entry(&self, k: &DeclKey) -> Option<(Found<'a>, Stop)> {
        let own = self.own.borrow().get(k).copied();
        own.or_else(|| self.around.as_ref()?.entry(k))
    }

    fn is_empty(&self) -> bool {
        self.own.borrow().is_empty() && self.around.as_ref().is_none_or(|a| a.is_empty())
    }
}

/// Diagnostics by place, in order.
struct Sorted<'a>(Vec<Spot<'a>>);

/// A diagnostic and its file.
pub type Found<'a> = (SourceFile, &'a Diagnostic);

/// The diagnostics at one place with their positions in the report.
struct Spot<'a> {
    source: FileId,
    range: Range<usize>,
    /// Those of no instance.
    all: Vec<(usize, Found<'a>)>,
    /// Those of an instance or block, by its path.
    of: FastMap<Path, Vec<(usize, Found<'a>)>>,
}

impl<'a> Spot<'a> {
    /// The first diagnostic that can be about something at `paths` and is
    /// `such`.
    fn first(&self, paths: &Paths, such: impl Fn(&Diagnostic) -> bool) -> Option<Found<'a>> {
        let first = |list: &[(usize, Found<'a>)], also: &dyn Fn(&Diagnostic) -> bool| {
            list.iter().find(|(_, (_, d))| such(d) && also(d)).copied()
        };
        let mut best = first(&self.all, &|_| true);
        if !self.of.is_empty() {
            let mut better = |f: Option<(usize, Found<'a>)>| {
                if let Some((i, _)) = f
                    && best.is_none_or(|(j, _)| i < j)
                {
                    best = f;
                }
            };
            for p in &paths.of {
                better(self.of.get(p).and_then(|l| first(l, &|_| true)));
            }
            for (p, code, message) in &paths.repeated {
                let same = |d: &Diagnostic| {
                    d.code == *code && crate::elab::issue_path(d).is_some_and(|(m, _)| m == message)
                };
                better(self.of.get(p).and_then(|l| first(l, &same)));
            }
            if best.is_none() {
                let external = |d: &Diagnostic| EXTERNAL.contains(&d.code);
                let mut above = paths.above.iter().filter_map(|p| self.of.get(p));
                best = above.find_map(|l| first(l, &external));
            }
        }
        best.map(|(_, f)| f)
    }
}

impl<'a> Sorted<'a> {
    fn new(list: Vec<Found<'a>>) -> Self {
        Self::at(list.into_iter().map(|f| (&f.1.span, f)).collect())
    }

    /// Those of a list, each with the place to find it at.
    fn at(mut list: Vec<(&'a Span, Found<'a>)>) -> Self {
        let key = |s: &Span| (s.source, s.range.start, s.range.end);
        list.sort_by_key(|(at, _)| key(at));
        let mut out: Vec<Spot<'a>> = Vec::new();
        for (i, (at, (file, d))) in list.into_iter().enumerate() {
            let last = out.last().map(|s| (s.source, s.range.start, s.range.end));
            if last != Some(key(at)) {
                out.push(Spot {
                    source: at.source,
                    range: at.range.clone(),
                    all: Vec::new(),
                    of: FastMap::default(),
                });
            }
            let Some(spot) = out.last_mut() else {
                continue;
            };
            let list = match crate::elab::issue_path(d) {
                Some((_, path)) => spot.of.entry(Path::new(path)).or_default(),
                None => &mut spot.all,
            };
            list.push((i, (file, d)));
        }
        Self(out)
    }

    /// The places that lie within one, from the first on.
    fn within(&self, file: FileId, range: &Range<usize>) -> impl Iterator<Item = &Spot<'a>> {
        let from = self
            .0
            .partition_point(|s| (s.source, s.range.start) < (file, range.start));
        let end = range.end;
        self.0[from..]
            .iter()
            .take_while(move |s| s.source == file && s.range.start <= end)
            .filter(move |s| s.range.end <= end)
    }

    /// The first diagnostic of this code, whatever it is about.
    fn any(&self, code: &str) -> Option<Found<'a>> {
        let all = self.0.iter();
        all.flat_map(|s| s.all.iter().chain(s.of.values().flatten()))
            .filter(|(_, (_, d))| d.code == code)
            .min_by_key(|(i, _)| *i)
            .map(|(_, f)| *f)
    }
}

/// A statement of an arena.
type StatementKey = (Arena, StmtId);

/// A statement with maps, for the errors of its header.
#[derive(Default)]
struct Statement {
    /// The formal part of the association of each actual, if it has one.
    formals: FastMap<ExprId, Option<ExprId>>,
    /// The formal parts of the generic map, then those of the port map.
    maps: [Vec<ExprId>; 2],
    /// The text of the statement; of a block statement, up to its
    /// declarative part.
    header: Option<Range<usize>>,
}

/// What a search looks at things for.
#[derive(Clone, Copy)]
struct About<'s, 'a> {
    /// The errors behind what is not given there.
    scope: &'s Rc<Scope<'a>>,
    within: &'s Within,
    /// Whether an error of choices can be the reason: a case generate statement
    /// with one generates nothing.
    choices: bool,
}

impl<'a> Causes<'a> {
    /// Look among the errors of `diagnostics`. Deviations the strict mode
    /// reports explain nothing, for they change no value, but for a read of
    /// what is not elaborated yet.
    pub fn new(files: &'a Files<'a>, diagnostics: &'a [(Arc<str>, Diagnostic)]) -> Self {
        let those = |f: fn(&Diagnostic) -> bool| {
            let placed = diagnostics
                .iter()
                .filter(|(_, d)| f(d))
                .filter_map(|(_, d)| Some((*files.all.get(&d.span.source)?, d)));
            Sorted::new(placed.collect())
        };
        let mut early = Vec::new();
        for (_, d) in diagnostics {
            if matches!(d.code, DEFERRED_EARLY | EARLY_READ)
                && let Some(file) = files.all.get(&d.span.source)
            {
                let call = d.related.iter().map(|(at, _)| at);
                early.extend(call.chain([&d.span]).map(|at| (at, (*file, d))));
            }
        }
        Self {
            db: files.db,
            project: files.project,
            files: &files.all,
            early: Sorted::at(early),
            errors: those(|d| {
                d.severity == Severity::Error && crate::base::strict::row(d.code).is_none()
            }),
            stops: those(|d| d.code == NOT_ELABORATED),
            missing: RefCell::default(),
            unit: Unit::default(),
            paths: RefCell::default(),
            formals: RefCell::default(),
            statement: RefCell::default(),
            index: Rc::new(Index::new(files.db, files.project)),
            of_instance: Cell::new(false),
        }
    }

    /// Look at things of this instance in what follows.
    pub fn enter(&mut self, unit: Unit<'a>) {
        self.unit = unit;
        self.paths.take();
        self.formals.take();
    }

    /// The root of the hierarchy, of this path.
    pub fn root(&mut self, lowered: &Arc<Lowered>, path: Path) -> Unit<'a> {
        self.unit(lowered, path, Rc::default(), Rc::default())
    }

    /// The instance `child` of `above`.
    pub fn child(&mut self, above: &Unit<'a>, child: usize, lowered: &Arc<Lowered>) -> Unit<'a> {
        let maps = above.lowered.as_ref().and_then(|l| {
            let maps = l.kids.get(child)?.maps;
            l.maps.get(maps as usize)
        });
        let Some(maps) = maps else {
            return self.unit(lowered, Path::new(""), Rc::default(), Rc::default());
        };
        self.enter(above.clone());
        let given = self.formals(maps);
        // What the unit around is not given means nothing in this one.
        let scope = Scope {
            own: RefCell::new(given.own.borrow().clone()),
            around: None,
        };
        let path = self.path(&maps.within);
        let above = self.around_region(maps.within.region).collect();
        self.unit(lowered, path, above, Rc::new(scope))
    }

    fn unit(
        &mut self,
        lowered: &Arc<Lowered>,
        path: Path,
        above: Rc<[Path]>,
        scope: Rc<Scope<'a>>,
    ) -> Unit<'a> {
        let mut blocks: Vec<Path> = Vec::with_capacity(lowered.steps.len());
        for (r, step) in lowered.unit.regions.iter().zip(&lowered.steps) {
            let around = r.parent.map_or(path, |p| blocks[p.index()]);
            blocks.push(around.then(&step.path));
        }
        let unit = Unit {
            lowered: Some(lowered.clone()),
            blocks: blocks.into(),
            above,
            scope,
            known: Rc::default(),
        };
        self.enter(unit.clone());
        // A block comes after the one around it, which gives it its actuals.
        // What was looked at before lies outside the block and cannot read
        // what this one is not given.
        for maps in lowered
            .maps
            .iter()
            .filter(|m| m.block && !m.lacks.is_empty())
        {
            let given = self.formals(maps);
            unit.scope.own.borrow_mut().extend(given.own.take());
        }
        unit
    }

    /// The paths of a block of the unit in question and of those around it.
    fn around_region(&self, region: RegionId) -> impl Iterator<Item = Path> {
        let regions = self.unit.lowered.as_ref().map(|l| &l.unit.regions);
        let up = move |r: &RegionId| regions?.get(r.index())?.parent;
        let around = std::iter::successors(Some(region), up);
        around.filter_map(|r| self.unit.blocks.get(r.index()).copied())
    }

    /// The path of a block of the unit in question or of a statement in it.
    fn path(&self, at: &Within) -> Path {
        let block = self.unit.blocks.get(at.region.index()).copied();
        let block = block.unwrap_or(Path::new(""));
        match &at.label {
            Some(l) => block.then(":").then(&l.to_string()),
            None => block,
        }
    }

    /// See [`Causes::paths`].
    fn paths(&self, at: &Within) -> Rc<Paths> {
        if let Some((last, p)) = &*self.paths.borrow()
            && last == at
        {
            return p.clone();
        }
        let mut out = Paths {
            above: self.unit.above.clone(),
            ..Paths::default()
        };
        if at.label.is_some() {
            out.of.push(self.path(at));
        }
        if let Some(l) = &self.unit.lowered {
            let mut region = Some(at.region);
            while let Some(r) = region {
                out.of.extend(self.unit.blocks.get(r.index()));
                for (first, code, message) in &l.steps[r.index()].repeated {
                    let first = self.unit.blocks[first.index()];
                    out.repeated.push((first, *code, message.clone()));
                }
                region = l.unit.regions[r.index()].parent;
            }
        }
        let out = Rc::new(out);
        self.paths.replace(Some((at.clone(), out.clone())));
        out
    }

    /// The first error at a place of a file about something `within` the
    /// unit that is `such`.
    fn find(
        &self,
        file: SourceFile,
        range: &Range<usize>,
        within: &Within,
        such: impl Fn(&Diagnostic) -> bool,
    ) -> Option<Found<'a>> {
        self.first(&self.errors, file, range, within, such)
    }

    fn first(
        &self,
        list: &Sorted<'a>,
        file: SourceFile,
        range: &Range<usize>,
        within: &Within,
        such: impl Fn(&Diagnostic) -> bool,
    ) -> Option<Found<'a>> {
        let mut paths = None;
        list.within(file.id(self.db), range).find_map(|s| {
            if !s.of.is_empty() {
                self.of_instance.set(true);
            }
            let paths = paths.get_or_insert_with(|| self.paths(within));
            s.first(paths, &such)
        })
    }

    /// The first syntax error at a place from `from` on, or else before it.
    fn syntax(
        &self,
        file: SourceFile,
        range: &Range<usize>,
        from: usize,
        within: &Within,
    ) -> Option<Found<'a>> {
        let after = from.clamp(range.start, range.end)..range.end;
        self.find(file, &after, within, is_syntax)
            .or_else(|| self.find(file, range, within, is_syntax))
    }

    /// The errors behind what the statement `g` of the unit in question does
    /// not give its component, unit or block.
    fn formals(&self, g: &Given) -> Rc<Scope<'a>> {
        let scope = Scope::within(&self.unit.scope);
        if !self.none() {
            for l in &g.lacks {
                if let Some(d) = self.lack(g, l, &scope) {
                    scope.own.borrow_mut().insert(l.key.clone(), (d, l.stop));
                }
            }
        }
        scope
    }

    /// The same for the statement of an entry of [`Lowered::maps`].
    fn formals_of(&self, maps: u32) -> Option<(Rc<Scope<'a>>, Arc<Lowered>)> {
        let lowered = self.unit.lowered.clone()?;
        if let Some((last, scope)) = &*self.formals.borrow()
            && *last == maps
        {
            return Some((scope.clone(), lowered));
        }
        let scope = self.formals(lowered.maps.get(maps as usize)?);
        self.formals.replace(Some((maps, scope.clone())));
        Some((scope, lowered))
    }

    /// The error behind the generic or port `l` that the statement `g` does
    /// not give, with those found for the statement before in `scope`.
    fn lack(&self, g: &Given, l: &Lack, scope: &Rc<Scope<'a>>) -> Option<Found<'a>> {
        let about = About {
            scope,
            within: &g.within,
            choices: false,
        };
        // The generic of a package seen through an instance.
        let of = |c: &Container, generic: &DeclKey| {
            let k = seen_in(self.db, self.project, c, generic)?;
            let found = scope.get(&k);
            found.or_else(|| self.stopped(l.stop, about, |s| s.declaration(&k, None)))
        };
        match &l.from {
            Origin::Map(list) => {
                let actuals = list.iter().map(|(_, x)| *x);
                let found = self.stopped(l.stop, self.around(g), |s| {
                    for x in actuals.clone() {
                        s.expr(g.arena, x);
                    }
                });
                found.or_else(|| {
                    let of = |x| self.association(g, &l.key, x, l.stop, scope);
                    actuals.clone().find_map(of)
                })
            }
            Origin::Missing { ports } => self.unassociated(g, &l.key, *ports),
            Origin::Local(k) => {
                (scope.get(k)).or_else(|| self.stopped(l.stop, about, |s| s.declaration(k, None)))
            }
            Origin::Binding(unit, x) => {
                let arena = Arena::Unit(*unit);
                let found = self.stopped(l.stop, self.around(g), |s| s.expr(arena, *x));
                found.or_else(|| self.not_written(*unit, *x, &g.within))
            }
            Origin::Library(site, generic) => of(site, generic),
            Origin::Package(from, site, generic) => {
                let of = |c: &Container| of(c, generic);
                // The package as the statement names it: that can be a
                // generic package, which the unit is not given all of.
                let named = match &**from {
                    Origin::Map(list) => {
                        let x = list.first().map(|(_, x)| *x);
                        x.and_then(|x| self.package_named(g.arena, x))
                    }
                    Origin::Binding(unit, x) => self.package_named(Arena::Unit(*unit), *x),
                    Origin::Local(k) => Some(Container::Decl(k.clone())),
                    Origin::Missing { .. } | Origin::Package(..) | Origin::Library(..) => None,
                };
                (named.as_ref().and_then(of)).or_else(|| of(site))
            }
        }
    }

    /// The unit in question, where the statement `g` is.
    fn around<'s>(&'s self, g: &'s Given) -> About<'s, 'a> {
        About {
            scope: &self.unit.scope,
            within: &g.within,
            choices: false,
        }
    }

    /// The package instance or generic package the actual `x` names.
    fn package_named(&self, arena: Arena, x: ExprId) -> Option<Container> {
        match self.index.meaning(arena, x)? {
            Res::Def(Def::Unit(u)) => Some(Container::Unit(u)),
            Res::Def(Def::Decl(k)) => Some(Container::Decl(k)),
            _ => None,
        }
    }

    fn statement(&self, g: &Given) -> Rc<Statement> {
        let key = (g.arena, g.stmt);
        if let Some((last, s)) = &*self.statement.borrow()
            && *last == key
        {
            return s.clone();
        }
        let s = Rc::new(statement(self.db, g));
        self.statement.replace(Some((key, s.clone())));
        s
    }

    /// The error of the association of the actual `x` with the generic or
    /// port `key` beside those in the text of `x`: at the formal part, where
    /// it or the map around it is not complete, or in the type of `key`.
    fn association(
        &self,
        g: &Given,
        key: &DeclKey,
        x: ExprId,
        stop: Stop,
        scope: &Rc<Scope<'a>>,
    ) -> Option<Found<'a>> {
        let file = g.arena.unit().file;
        let s = self.statement(g);
        let place = |x: ExprId| crate::elab::place(self.db, g.arena, Loc::Expr(x));
        let formal = s.formals.get(&x).copied().flatten().and_then(place);
        let at_formal = formal
            .as_ref()
            .and_then(|r| self.find(file, r, &g.within, |_| true));
        if at_formal.is_some() {
            return at_formal;
        }
        match self.fact(g.arena, x) {
            Fact::Typed(_) => None,
            Fact::Deferred(_) => {
                let about = About {
                    scope,
                    within: &g.within,
                    choices: false,
                };
                self.stopped(stop, about, |s| s.declaration(key, None))
            }
            Fact::None | Fact::Error => {
                let header = s.header.as_ref()?;
                let from = formal
                    .or_else(|| place(x))
                    .map_or(header.start, |r| r.start);
                self.syntax(file, header, from, &g.within)
            }
        }
    }

    /// The syntax error where a map of a binding indication of `unit` lacks
    /// the actual `x`.
    fn not_written(&self, unit: UnitSource, x: ExprId, within: &Within) -> Option<Found<'a>> {
        let (exprs, map) = crate::hir::decl_exprs_with_source_map(self.db, unit);
        if map.expr_node(x).is_some() {
            return None;
        }
        let of_decls = exprs.decls.iter().filter_map(|d| match d {
            DeclData::ConfigurationSpec { binding, .. } => Some(binding),
            _ => None,
        });
        let of_regions = exprs.regions.iter().filter_map(|r| match r {
            RegionData::ComponentConfiguration { binding, .. } => binding.as_ref(),
            _ => None,
        });
        // The error comes after what is written before the actual.
        let from = of_decls.chain(of_regions).find_map(|b| {
            let aspect = match b.aspect {
                Some(EntityAspect::Entity { name, .. } | EntityAspect::Configuration(name)) => {
                    Some(name)
                }
                _ => None,
            };
            let mut last = aspect.and_then(|x| map.expr_node(x));
            for a in [&b.generic_map, &b.port_map]
                .into_iter()
                .flatten()
                .flatten()
            {
                let written = |x: ExprId| map.expr_node(x);
                last = a.formal.and_then(written).or(last);
                if let Actual::Expr(y) | Actual::Inertial(y) = a.actual {
                    if y == x {
                        return last;
                    }
                    last = written(y).or(last);
                }
            }
            None
        })?;
        let whole = whole_unit(self.db, unit)?;
        self.syntax(unit.file, &(from.1..whole.end), from.1, within)
    }

    fn fact(&self, arena: Arena, x: ExprId) -> Fact {
        let typed = crate::infer::infer_arena(self.db, self.project, arena);
        typed.fact(x).cloned().unwrap_or_default()
    }

    /// The error that says that `key` needs an actual and has none, or the
    /// one in the generic map or port map because of which none says so.
    fn unassociated(&self, g: &Given, key: &DeclKey, ports: bool) -> Option<Found<'a>> {
        let file = g.arena.unit().file;
        let s = self.statement(g);
        let missing = self.missing(g.arena);
        let key = key.uninstantiated();
        let declared = declaration_range(self.db, &key);
        let reported = missing
            .get(&key)
            .into_iter()
            .flatten()
            .find_map(|(code, message)| {
                let such = |d: &Diagnostic| d.code == *code && d.message == *message;
                let here = (s.header.as_ref()).and_then(|r| self.find(file, r, &g.within, such));
                // One of a block without the map is reported at the formal.
                here.or_else(|| {
                    self.find(key.arena.unit().file, declared.as_ref()?, &g.within, such)
                })
            });
        reported
            .or_else(|| {
                s.maps[usize::from(ports)].iter().find_map(|f| {
                    let r = crate::elab::place(self.db, g.arena, Loc::Expr(*f))?;
                    self.find(file, &r, &g.within, |_| true)
                })
            })
            .or_else(|| {
                let header = s.header.as_ref()?;
                self.syntax(file, header, header.start, &g.within)
            })
    }

    fn missing(&self, arena: Arena) -> Rc<Missing> {
        let new = || {
            let typed = crate::infer::infer_arena(self.db, self.project, arena);
            let mut out = Missing::default();
            for (k, code, message) in &typed.missing {
                let list = out.entry(k.clone()).or_default();
                list.push((*code, message.clone()));
            }
            Rc::new(out)
        };
        self.missing
            .borrow_mut()
            .entry(arena)
            .or_insert_with(new)
            .clone()
    }

    /// Whether the unit in question is given all its generics and ports.
    pub fn given_all(&self) -> bool {
        self.unit.scope.is_empty()
    }

    /// The error that is the reason of `gap`, something of the unit in
    /// question, if one is, and whether that is so in every instance of
    /// every unit with the gap.
    pub fn of(&self, gap: &Gap, within: &Within) -> (Option<Found<'a>>, bool) {
        if self.none() {
            return (None, true);
        }
        self.of_instance.set(false);
        let found = self.reason(gap, within);
        let statement = match gap {
            Gap::Stopped { maps, .. } | Gap::Denoted(_, maps) => maps.is_some(),
            Gap::Read { around, .. } => matches!(around, Some(Around::Statement(..))),
            Gap::Reported { .. } => true,
            _ => false,
        };
        let same = !statement && self.given_all() && !self.of_instance.get();
        (found, same)
    }

    fn reason(&self, gap: &Gap, within: &Within) -> Option<Found<'a>> {
        let unit = About {
            scope: &self.unit.scope,
            within,
            choices: false,
        };
        let statement = |maps: &Option<u32>| maps.and_then(|m| self.formals_of(m));
        match gap {
            Gap::Open | Gap::Unsupported(_) => None,
            Gap::Calls(key) => self.unit.scope.get(key),
            Gap::Denoted(key, maps) => match statement(maps) {
                Some((scope, _)) => scope.get(key),
                None => self.unit.scope.get(key),
            },
            Gap::Stopped {
                key,
                stop,
                subtype,
                maps,
            } => {
                let given = statement(maps);
                let scope = given.as_ref().map_or(unit.scope, |(s, _)| s);
                let part = match subtype {
                    true => object_range(self.db, key, |o| Some(o.subtype)),
                    false => specified_range(self.db, key),
                };
                let about = About {
                    scope,
                    within,
                    choices: false,
                };
                self.stopped(*stop, about, |s| s.declaration(key, part.clone()))
            }
            Gap::Read {
                at, around, stop, ..
            } => {
                let about = About {
                    choices: matches!(around, Some(Around::CaseGenerate)),
                    ..unit
                };
                let found = self.stopped(*stop, about, |search| {
                    for (arena, at) in at {
                        // One of several architectures of the same name.
                        if *at == Loc::Region(ItemTree::ROOT) {
                            search.unit(arena.unit());
                        }
                        if let Some(r) = crate::elab::place(self.db, *arena, *at) {
                            search.text(arena.unit().file, r, None);
                        }
                    }
                });
                if found.is_some() || !by_error(*stop) {
                    return found;
                }
                let Some((arena, Loc::Expr(x))) = at.first() else {
                    return None;
                };
                match around.as_ref()? {
                    Around::Statement(maps, Some(key)) => {
                        let (scope, lowered) = self.formals_of(*maps)?;
                        let g = &lowered.maps[*maps as usize];
                        self.association(g, key, *x, *stop, &scope)
                    }
                    // An expression that is not there is typed as an error.
                    _ if !matches!(self.fact(*arena, *x), Fact::None | Fact::Error) => None,
                    Around::Statement(maps, None) => {
                        let lowered = self.unit.lowered.as_ref()?;
                        let g = lowered.maps.get(*maps as usize)?;
                        let header = self.statement(g).header.clone()?;
                        self.syntax(arena.unit().file, &header, header.start, within)
                    }
                    Around::Within(at, s, after, before) => {
                        let Arena::Body(body) = *at else {
                            return None;
                        };
                        let (_, map) = hir::body_with_source_map(self.db, body);
                        let node = |s: &StmtId| map.stmt_node(*s);
                        let (start, end, _) = node(s)?;
                        let start = after.as_ref().and_then(node).map_or(start, |n| n.1);
                        let end = before.as_ref().and_then(node).map_or(end, |n| n.0);
                        let r = start..end.max(start);
                        self.syntax(arena.unit().file, &r, r.start, within)
                    }
                    Around::CaseGenerate => None,
                    Around::Declaration(key) => {
                        let r = declaration_range(self.db, key)?;
                        self.syntax(arena.unit().file, &r, r.start, within)
                    }
                }
            }
            Gap::Binding { arena, at } => {
                let found = crate::elab::place(self.db, *arena, *at)
                    .and_then(|r| self.find(arena.unit().file, &r, within, |_| true));
                found.or_else(|| match at {
                    Loc::Expr(x) => self.not_written(arena.unit(), *x, within),
                    _ => None,
                })
            }
            Gap::Reported {
                arena,
                at,
                code,
                message,
            } => {
                let range = crate::elab::place(self.db, *arena, *at)?;
                let file = arena.unit().file;
                let same = |d: &Diagnostic| {
                    d.code == *code && crate::elab::issue_path(d).is_some_and(|(m, _)| m == message)
                };
                self.find(file, &range, within, same)
                    .or_else(|| self.find(file, &range, within, |d| d.code == *code))
            }
            Gap::Limit { deep, arena, at } => {
                use crate::elab::code::{DEPTH, INSTANCES, WITHHELD};
                let code = if *deep { DEPTH } else { INSTANCES };
                let range = crate::elab::place(self.db, *arena, *at)?;
                let here = self.find(arena.unit().file, &range, within, |d| d.code == code);
                // Only so many of the instances beyond the depth have a
                // report of their own, and only the first one beyond the
                // number of instances has.
                here.or_else(|| self.errors.any(WITHHELD).filter(|_| *deep))
                    .or_else(|| self.errors.any(code))
            }
        }
    }

    /// The error that is the reason evaluation stopped, from the places
    /// `start` adds to a search on.
    fn stopped(
        &self,
        stop: Stop,
        about: About<'_, 'a>,
        start: impl Fn(&mut Search<'a>),
    ) -> Option<Found<'a>> {
        let search = || {
            let mut search = Search::new(self.index.clone(), about.scope.clone());
            start(&mut search);
            search
        };
        // What gives something no value has a report where it is read. An
        // error on the way there did not stop the evaluation.
        let warned = without_value(stop);
        if (warned || read_early(stop))
            && !(self.stops.0.is_empty() && self.early.0.is_empty())
            && let Some(d) = {
                let look = |p: &Place| self.warning(p, stop, about.within);
                self.nearest(&mut search(), stop, about, true, look).0
            }
        {
            return self.behind(d, stop, about);
        }
        // What the tool does not do stops evaluation without any error, but
        // for one in what stopped it, or behind what the unit is not given:
        // that stops what reads it in the same way. A generic that is not
        // known at all stops it as one that is not elaborated.
        if own_limit(stop) {
            let mut search = search();
            search.narrow = true;
            let look = |p: &Place| match p {
                Place::Given(k) => {
                    let (d, by) = about.scope.entry(k)?;
                    (by == stop || stop == Stop::NotStatic(Why::Generic)).then_some(d)
                }
                Place::Text(file, range, _) => self.construct(*file, range, stop, about),
                Place::Subprogram(file, range) => {
                    let no_body = |d: &Diagnostic| d.code == MISSING_COMPLETION;
                    let called = stop == Stop::NotStatic(Why::Call);
                    let found = || self.find(*file, range, about.within, no_body);
                    called.then(found).flatten()
                }
                Place::Cycle(_) => None,
            };
            return self.nearest(&mut search, stop, about, false, look).0;
        }
        let mut search = search();
        let roots: Vec<Place> = search.queue.iter().cloned().collect();
        let error = |p: &Place| self.error(p, stop, about);
        let (found, beyond) = self.nearest(&mut search, stop, about, false, error);
        if found.is_some() {
            return found;
        }
        let found = self.beyond(&mut search, stop, warned, error).or(beyond);
        // A declaration is met by its parts and its whole text together, so
        // what lies beyond the one lies beyond the others.
        let whole = roots.last();
        let one = whole.is_some_and(|w| roots.iter().all(|p| w.holds(p)));
        if one && self.keeps(about) {
            let within = self.of_instance.get().then(|| about.within.clone());
            let question = Question {
                stop,
                warnings: false,
                within,
            };
            let mut known = self.unit.known.borrow_mut();
            let answers = known.entry(question).or_default();
            answers.extend(roots.into_iter().map(|p| (p, Answer::Beyond(found))));
        }
        found
    }

    /// The error in the context clauses of the units with a name that denotes
    /// nothing, or in the instantiation of a package that is not what its
    /// declaration says.
    fn beyond(
        &self,
        search: &mut Search<'a>,
        stop: Stop,
        warned: bool,
        error: impl Fn(&Place) -> Option<Found<'a>>,
    ) -> Option<Found<'a>> {
        let mut next = 0;
        while let Some(&unit) = search.units.get(next) {
            next += 1;
            search.context(unit);
            if let Some(d) = nearest(search, &error) {
                return Some(d);
            }
        }
        if by_error(stop) || warned {
            let mut next = 0;
            while let Some(c) = search.containers.get(next).cloned() {
                next += 1;
                search.container(&c);
                if let Some(d) = nearest(search, &error) {
                    return Some(d);
                }
            }
        }
        None
    }

    /// Whether what a search finds holds for others of the unit in question:
    /// what a statement does not give is that of the statement alone.
    fn keeps(&self, about: About<'_, 'a>) -> bool {
        Rc::ptr_eq(about.scope, &self.unit.scope)
    }

    /// What `look` finds in the places of the search, nearest place first,
    /// and what earlier searches found beyond those on the way. Where they
    /// were before this one goes no further.
    fn nearest(
        &self,
        search: &mut Search<'a>,
        stop: Stop,
        about: About<'_, 'a>,
        warnings: bool,
        look: impl Fn(&Place) -> Option<Found<'a>>,
    ) -> (Option<Found<'a>>, Option<Found<'a>>) {
        if !self.keeps(about) {
            return (nearest(search, look), None);
        }
        let question = |within| Question {
            stop,
            warnings,
            within,
        };
        let (everywhere, here) = (question(None), question(Some(about.within.clone())));
        let take = |q| self.unit.known.borrow_mut().remove(q).unwrap_or_default();
        let (mut known, mut known_here) = (take(&everywhere), take(&here));
        let before = self.of_instance.replace(false);
        // The places met, each with the one that led to it and its distance.
        let mut met: Vec<(Place, Option<usize>, u32)> = Vec::new();
        let mut from: VecDeque<(Option<usize>, u32)> = VecDeque::new();
        from.resize(search.queue.len(), (None, 0));
        let mut best: Option<(Found<'a>, u32, usize)> = None;
        let mut beyond = None;
        while let (Some(place), Some((parent, at))) = (search.queue.pop_front(), from.pop_front()) {
            if best.is_some_and(|(_, far, _)| far <= at) {
                break;
            }
            self.db.note_steps("places searched for causes", 1);
            let number = met.len();
            met.push((place.clone(), parent, at));
            let answer = known.get(&place).or_else(|| {
                let answer = known_here.get(&place)?;
                self.of_instance.set(true);
                Some(answer)
            });
            match answer {
                Some(Answer::Near(d, far)) => {
                    if best.is_none_or(|(_, b, _)| at + far < b) {
                        best = Some((*d, at + far, number));
                    }
                    continue;
                }
                Some(Answer::Beyond(d)) => {
                    beyond = beyond.or(*d);
                    continue;
                }
                None => {}
            }
            if let Some(d) = look(&place) {
                best = Some((d, at, number));
                break;
            }
            if let Place::Text(file, range, through) = place {
                search.names(file, &range, through);
                from.resize(search.queue.len(), (Some(number), at + 1));
            }
        }
        let of_instance = self.of_instance.get();
        self.of_instance.set(before | of_instance);
        let keep = match of_instance {
            true => &mut known_here,
            false => &mut known,
        };
        match best {
            // It is as near to each place on the way to it, and to the whole
            // declaration that was met together with a part of it.
            Some((d, far, last)) => {
                let mut on = Some(last);
                while let Some(i) = on {
                    let (place, parent, at) = &met[i];
                    let near = Answer::Near(d, far - at);
                    keep.insert(place.clone(), near);
                    if let Some((whole, p, _)) = met.get(i + 1)
                        && p == parent
                        && whole.holds(place)
                    {
                        keep.insert(whole.clone(), near);
                    }
                    on = *parent;
                }
            }
            // Without an answer yet, the names that denote nothing and the
            // package instances of these places are still to be looked at.
            None if beyond.is_none()
                && (warnings
                    || search.narrow
                    || search.units.is_empty() && search.containers.is_empty()) =>
            {
                let nothing = met.into_iter().map(|(p, ..)| (p, Answer::Beyond(None)));
                keep.extend(nothing);
            }
            None => {}
        }
        let kept = [(everywhere, known), (here, known_here)];
        let kept = kept.into_iter().filter(|(_, answers)| !answers.is_empty());
        self.unit.known.borrow_mut().extend(kept);
        (best.map(|(d, ..)| d), beyond)
    }

    /// The error in a construct of a text that stops evaluation as `stop`
    /// does without any error as well.
    fn construct(
        &self,
        file: SourceFile,
        range: &Range<usize>,
        stop: Stop,
        about: About<'_, 'a>,
    ) -> Option<Found<'a>> {
        let kinds: &[Construct] = match stop {
            // A range that is not complete is read as a subtype.
            Stop::NotStatic(Why::Attribute) => &[Construct::Attribute, Construct::Subtype],
            Stop::NotStatic(Why::Object | Why::Alias) => {
                &[Construct::Name, Construct::Range, Construct::External]
            }
            Stop::NotStatic(Why::External) => &[Construct::External],
            _ => return None,
        };
        // Most texts have no error.
        self.find(file, range, about.within, |_| true)?;
        let names = self.index.names(file);
        kinds.iter().find_map(|&kind| {
            let mut parts = names.constructs(kind, range);
            parts.find_map(|r| {
                self.find(file, &r, about.within, |d| match kind {
                    Construct::Attribute
                    | Construct::Name
                    | Construct::Range
                    | Construct::External => can_stop(stop, about, d),
                    Construct::Subtype => is_syntax(d),
                })
            })
        })
    }

    /// The error that is the reason of a warning, if one is: at the
    /// name read, as where a deferred constant is named too early, or in what
    /// has no value there, as a constant without a full declaration or an
    /// instance of the package around it, or behind another such warning.
    fn behind(
        &self,
        mut warning: Found<'a>,
        stop: Stop,
        about: About<'_, 'a>,
    ) -> Option<Found<'a>> {
        let mut search = Search::new(self.index.clone(), about.scope.clone());
        loop {
            // A read of what is not elaborated yet is an error in strict mode
            // only, and nothing is behind it.
            if matches!(warning.1.code, DEFERRED_EARLY | EARLY_READ) {
                let strict = warning.1.code == EARLY_READ && self.project.strict(self.db);
                return strict.then_some(warning);
            }
            let (file, read) = self.read(warning)?;
            if let Some(d) = self.find(file, &read, about.within, |d| can_stop(stop, about, d)) {
                return Some(d);
            }
            search.queue.clear();
            search.without_value(file, &read);
            let places: Vec<Place> = search.queue.drain(..).collect();
            if let Some(d) = places.iter().find_map(|p| self.error(p, stop, about)) {
                return Some(d);
            }
            let mut stops = places.iter();
            warning = stops.find_map(|p| self.warning(p, stop, about.within))?;
        }
    }

    /// Whether the report has no error that can be a reason.
    fn none(&self) -> bool {
        self.errors.0.is_empty() && (self.early.0.is_empty() || !self.project.strict(self.db))
    }

    /// What says at a place that evaluation stopped as in `stop`.
    fn warning(&self, place: &Place, stop: Stop, within: &Within) -> Option<Found<'a>> {
        let early = || self.at(&self.early, place, within);
        let stops = || self.at(&self.stops, place, within);
        let early = read_early(stop).then(early).flatten();
        early.or_else(|| without_value(stop).then(stops).flatten())
    }

    /// Where the warning `stop` read something without a value: a warning in a
    /// call or a package instance is at that and notes the place of the name.
    fn read(&self, (file, stop): Found<'a>) -> Option<(SourceFile, Range<usize>)> {
        match stop.related.first() {
            Some((span, _)) => Some((*self.files.get(&span.source)?, span.range.clone())),
            None => Some((file, stop.span.range.clone())),
        }
    }

    /// The error of a place that can be why evaluation stopped.
    fn error(&self, place: &Place, stop: Stop, about: About<'_, 'a>) -> Option<Found<'a>> {
        match place {
            Place::Text(file, range, _) => {
                self.find(*file, range, about.within, |d| can_stop(stop, about, d))
            }
            Place::Given(k) => about.scope.get(k),
            // Their texts are places as well.
            Place::Subprogram(..) => None,
            Place::Cycle(unit) => {
                let peers =
                    crate::resolve::cycle_peers_query(self.db, self.project, unit.file, unit.ast);
                std::iter::once(unit).chain(peers.iter()).find_map(|u| {
                    let range = whole_unit(self.db, *u)?;
                    self.find(u.file, &range, about.within, |d| d.code == DEPENDENCY_CYCLE)
                })
            }
        }
    }

    fn at(&self, list: &Sorted<'a>, place: &Place, within: &Within) -> Option<Found<'a>> {
        match place {
            Place::Text(file, range, _) => self.first(list, *file, range, within, |_| true),
            Place::Cycle(_) | Place::Given(_) | Place::Subprogram(..) => None,
        }
    }
}

/// The errors of binding an external name to an object.
const EXTERNAL: [&str; 7] = {
    use crate::elab::code::*;
    [
        PATH_REGION,
        GENERATE_ELEMENT,
        NO_OBJECT,
        EXTERNAL_CLASS,
        EXTERNAL_TYPE,
        EXTERNAL_VIEW,
        NOT_YET_ELABORATED,
    ]
};

/// Whether a diagnostic is one of the lexer or the parser.
fn is_syntax(d: &Diagnostic) -> bool {
    d.code.starts_with("DT00") || d.code.starts_with("DT01")
}

/// Whether an error can be the reason of a stop: package instances have no
/// end only where a package is instantiated inside itself, and an error of
/// choices matters to a case generate statement alone.
fn can_stop(stop: Stop, about: About<'_, '_>, d: &Diagnostic) -> bool {
    (stop != Stop::NotStatic(Why::Endless) || d.code == WRONG_KIND)
        && (about.choices || !is_of_choices(d))
}

/// Whether an error is one of the choices together, or of the type a selector
/// may have. It stands at the selector or a choice, but stops the evaluation of
/// neither.
fn is_of_choices(d: &Diagnostic) -> bool {
    use crate::eval::choices::code::*;
    matches!(
        d.code,
        crate::infer::code::SELECTOR
            | CHOICE_MISSING
            | CHOICE_TWICE
            | CHOICE_OUTSIDE
            | CHOICE_LENGTH
    )
}

/// Whether evaluation stopped at what the tool does not do. A part with an
/// error stops it as that part is stopped. Packages that wait for each other
/// are legal by themselves: a report where one is read says otherwise.
fn own_limit(stop: Stop) -> bool {
    !by_error(stop) && (!without_value(stop) || stop == Stop::NotStatic(Why::Parts))
}

/// Whether evaluation stopped at what elaboration gives no value.
fn without_value(stop: Stop) -> bool {
    matches!(
        stop,
        Stop::NotStatic(
            Why::DeferredConstant
                | Why::Cycle
                | Why::Parts
                | Why::Local
                | Why::Endless
                | Why::Instance
        )
    )
}

/// Whether evaluation can have stopped at a read of a declaration that is not
/// elaborated yet.
fn read_early(stop: Stop) -> bool {
    use Why::{Cycle, DeferredConstant, Order, Parts};
    matches!(
        stop,
        Stop::NotStatic(DeferredConstant | Cycle | Order | Parts)
    )
}

/// Whether evaluation stopped at something with an error, or that typing
/// gives no type, which can be for an error as well.
fn by_error(stop: Stop) -> bool {
    matches!(stop, Stop::Failed | Stop::NotStatic(Why::Typing))
}

/// The generic `k` of an uninstantiated package, seen through the instance
/// or generic package `c`.
fn seen_in(db: &dyn Db, project: Project, c: &Container, k: &DeclKey) -> Option<DeclKey> {
    let of = ty::instance_types(db, project, c.clone()).of.clone()?;
    let shape = ty::shape(db, project, c, &of)?;
    Some(DeclKey {
        instance: Some(shape.inst),
        ..k.clone()
    })
}

fn statement(db: &dyn Db, g: &Given) -> Statement {
    let Arena::Body(id) = g.arena else {
        return Statement::default();
    };
    let (body, map) = hir::body_with_source_map(db, id);
    let kind = &body.stmt(g.stmt).kind;
    let (generic_map, port_map) = match kind {
        StmtKind::Instance {
            generic_map,
            port_map,
            ..
        }
        | StmtKind::Block {
            generic_map,
            port_map,
            ..
        } => (generic_map, port_map),
        _ => return Statement::default(),
    };
    let mut formals = FastMap::default();
    let maps = [generic_map, port_map].map(|m| {
        let list = m.iter().flatten();
        list.filter_map(|a| {
            if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
                formals.insert(x, a.formal);
            }
            a.formal
        })
        .collect()
    });
    let whole = map.stmt_node(g.stmt).map(|(start, end, _)| start..end);
    let header = match kind {
        StmtKind::Block { region, .. } => block_header(db, g.arena.unit(), *region).or(whole),
        _ => whole,
    };
    Statement {
        formals,
        maps,
        header,
    }
}

/// The text of a block statement before its declarative part.
fn block_header(db: &dyn Db, unit: UnitSource, region: hir::RegionId) -> Option<Range<usize>> {
    use crate::syntax::ast::{AstNode, BlockStatement};
    let tree = hir::item_tree(db, unit);
    let hir::Owner::Block { ast } = tree.region(region).owner else {
        return None;
    };
    let node = crate::index::ast_id_map(db, unit.file)
        .ptr(ast)?
        .to_node(&crate::db::parse(db, unit.file).tree)?;
    let whole = node.text_range();
    let block = BlockStatement::cast(node)?;
    let declarations = block.declarative_part().map(|d| d.syntax().text_range());
    let statements = block.statements().map(|s| s.syntax().text_range());
    let end = declarations
        .into_iter()
        .chain(statements)
        .map(|r| r.start)
        .min();
    Some(whole.start..end.unwrap_or(whole.end))
}

/// What `look` finds in the places of the search, nearest place first.
fn nearest<'a>(
    search: &mut Search<'_>,
    look: impl Fn(&Place) -> Option<Found<'a>>,
) -> Option<Found<'a>> {
    while let Some(place) = search.queue.pop_front() {
        search.db.note_steps("places searched for causes", 1);
        if let Some(d) = look(&place) {
            return Some(d);
        }
        if let Place::Text(file, range, through) = place {
            search.names(file, &range, through);
        }
    }
    None
}

/// Where the error behind something can be.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Place {
    /// A text, and what its names denote: in a package seen through an
    /// instance, what they denote there.
    Text(SourceFile, Range<usize>, Option<Arc<Instance>>),
    /// The report that a unit depends on itself through others.
    Cycle(UnitSource),
    /// The instance of the unit in question, which does not give it this.
    Given(DeclKey),
    /// The declaration of a subprogram without a body.
    Subprogram(SourceFile, Range<usize>),
}

impl Place {
    /// Whether this is a text that `other` is part of, seen alike.
    fn holds(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(file, whole, i), Self::Text(f, part, j)) => {
                file == f && whole.start <= part.start && part.end <= whole.end && i == j
            }
            _ => false,
        }
    }
}

struct Search<'a> {
    db: &'a dyn Db,
    project: Project,
    index: Rc<Index<'a>>,
    scope: Rc<Scope<'a>>,
    queue: VecDeque<Place>,
    seen: FastSet<Place>,
    /// Whether to follow a name only to what evaluation reads of it, not to
    /// all that its declaration says.
    narrow: bool,
    /// The design units with a name met that denotes nothing, in that order:
    /// a context clause with an error can be why.
    units: Vec<UnitSource>,
    /// The package instances met.
    containers: Vec<Container>,
    /// Where the declarations of these are.
    shapes: FastMap<Container, Option<ty::Shape>>,
}

impl<'a> Search<'a> {
    fn new(index: Rc<Index<'a>>, scope: Rc<Scope<'a>>) -> Self {
        Self {
            db: index.db,
            project: index.project,
            index,
            scope,
            queue: VecDeque::new(),
            seen: FastSet::default(),
            narrow: false,
            units: Vec::new(),
            containers: Vec::new(),
            shapes: FastMap::default(),
        }
    }

    fn push(&mut self, place: Place) {
        if self.seen.insert(place.clone()) {
            self.queue.push_back(place);
        }
    }

    fn text(&mut self, file: SourceFile, range: Range<usize>, through: Option<Arc<Instance>>) {
        self.push(Place::Text(file, range, through));
    }

    fn expr(&mut self, arena: Arena, x: ExprId) {
        if let Some(r) = crate::elab::place(self.db, arena, Loc::Expr(x)) {
            self.text(arena.unit().file, r, None);
        }
    }

    /// Look for the report that `unit`, which declares a package instance,
    /// depends on itself: the instance then has no values.
    fn cycle(&mut self, unit: UnitSource) {
        if crate::resolve::depends_on_itself(self.db, self.project, unit) {
            self.push(Place::Cycle(unit));
        }
    }

    /// Whether the design unit at a place and `target` depend on each other:
    /// what the one names in the other denotes nothing (LRM 13.5).
    fn on_cycle(&self, file: SourceFile, at: usize, target: UnitSource) -> bool {
        let peers =
            crate::resolve::cycle_peers_query(self.db, self.project, target.file, target.ast);
        peers.iter().any(|u| {
            u.file == file && whole_unit(self.db, *u).is_some_and(|r| r.start <= at && at < r.end)
        })
    }

    /// Look at a declaration, or at `part` of it, and at the body of a
    /// subprogram, the full declaration of a deferred constant (LRM 4.8) or
    /// the actual of a generic of a package instance.
    fn declaration(&mut self, key: &DeclKey, part: Option<Range<usize>>) {
        if self.scope.get(key).is_some() {
            self.push(Place::Given(key.clone()));
        }
        let unit = key.arena.unit();
        // Its value depends on the expression first.
        if part.is_none()
            && let Some(r) = object_range(self.db, key, |o| o.value)
        {
            self.text(unit.file, r, key.instance.clone());
        }
        if let Some(r) = part.or_else(|| declaration_range(self.db, key)) {
            self.text(unit.file, r, key.instance.clone());
        }
        if let Some(i) = &key.instance {
            self.generic(i, key);
            if !self.containers.contains(&i.container) {
                self.containers.push(i.container.clone());
            }
        }
        let plain = key.uninstantiated();
        // The query gives a constant that is not deferred itself.
        if let Some((arena, d)) =
            crate::eval::deferred_full_query(self.db, self.project, plain.clone())
            && let Some(full) = table_of(self.db, arena).key(d)
            && *full != plain
        {
            let full = DeclKey {
                instance: key.instance.clone(),
                ..full.clone()
            };
            self.declaration(&full, None);
        }
        if let Some(DeclKind::Subprogram { .. }) = crate::ty::decl_kind(self.db, &plain)
            && let Some(BodyId::Subprogram(u, ast)) =
                crate::ir::subprogram_body_query(self.db, self.project, plain)
            && let Some(p) = crate::index::ast_id_map(self.db, u.file).ptr(ast)
        {
            self.text(u.file, p.range.clone(), key.instance.clone());
        }
    }

    /// Look at the declaration that a name denotes, which is the first one in
    /// the prefix of an attribute that `reads` this of it, if any: nothing for
    /// one that is not predefined. A narrow search looks at no more than
    /// evaluation reads there: the value of a signal or variable is none of
    /// it before the design runs.
    fn follow(&mut self, key: &DeclKey, reads: Option<Reads>) {
        if reads == Some(Reads::Specification) {
            return;
        }
        if !self.narrow {
            return self.declaration(key, None);
        }
        let plain = key.uninstantiated();
        let file = key.arena.unit().file;
        let subtype = match (reads, crate::ty::decl_kind(self.db, key)) {
            (_, Some(DeclKind::Subprogram { .. })) => {
                let body = crate::ir::subprogram_body_query(self.db, self.project, plain.clone());
                if body.is_none()
                    && let Some(r) = declaration_range(self.db, &plain)
                {
                    self.push(Place::Subprogram(file, r));
                }
                false
            }
            (
                _,
                Some(
                    DeclKind::Signal { .. }
                    | DeclKind::Variable { .. }
                    | DeclKind::File
                    | DeclKind::InterfaceObject {
                        class: ObjectClass::Signal | ObjectClass::Variable | ObjectClass::File,
                        ..
                    },
                ),
            ) => true,
            // An object with a constraint of its own takes no index range
            // from its value (LRM 5.3.2.2).
            (Some(Reads::Subtype), Some(_)) => constrained(self.db, key),
            _ => false,
        };
        let part = subtype.then(|| object_range(self.db, key, |o| Some(o.subtype)));
        self.declaration(key, part.flatten());
    }

    /// Look at the actual that the package instance `i` associates with
    /// `key`, if that is a generic of the package.
    fn generic(&mut self, i: &Arc<Instance>, key: &DeclKey) {
        let plain = key.uninstantiated();
        let types = ty::instance_types(self.db, self.project, i.container.clone());
        let Some(n) = types.formals.iter().position(|f| f.key == plain) else {
            return;
        };
        let Some((arena, _, map)) = ty::generic_map(self.db, &i.container) else {
            return;
        };
        let named = |f: ExprId| match self.index.meaning(arena, f) {
            Some(Res::Formal(Some(Def::Decl(k)))) => Some((k.uninstantiated(), true)),
            _ => None,
        };
        let through = match &i.container {
            Container::Decl(c) => c.instance.clone(),
            Container::Unit(_) => None,
        };
        if let ty::Associated::Whole(Actual::Expr(x)) = ty::association(named, &map, n, &plain)
            && let Some(r) = crate::elab::place(self.db, arena, Loc::Expr(*x))
        {
            self.text(arena.unit().file, r, through);
        }
    }

    /// The declaration `k`, seen through no instance, as a name in a text of
    /// a package seen `through` an instance denotes it there.
    fn inside(&mut self, k: &DeclKey, through: Option<&Arc<Instance>>) -> DeclKey {
        let Some(i) = through.filter(|_| k.instance.is_none()) else {
            return k.clone();
        };
        let (db, project) = (self.db, self.project);
        let shape = self.shapes.entry(i.container.clone()).or_insert_with(|| {
            let of = ty::instance_types(db, project, i.container.clone())
                .of
                .clone()?;
            ty::shape(db, project, &i.container, &of)
        });
        match shape {
            Some(s) if s.inside(k) => DeclKey {
                instance: Some(i.clone()),
                ..k.clone()
            },
            _ => k.clone(),
        }
    }

    fn unit(&mut self, unit: UnitSource) {
        if let Some(node) = super::unit_node(self.db, unit) {
            self.text(unit.file, node.text_range(), None);
        }
    }

    /// Look at the instantiation of a package.
    fn container(&mut self, c: &Container) {
        match c {
            Container::Unit(u) => self.unit(*u),
            Container::Decl(k) => {
                if let Some(r) = declaration_range(self.db, k) {
                    self.text(k.arena.unit().file, r, k.instance.clone());
                }
            }
        }
    }

    /// Look at what the names in a range denote, and at the package
    /// instances they are seen through, which navigation leaves out. Take
    /// note of the units with names that denote nothing.
    fn names(&mut self, file: SourceFile, range: &Range<usize>, through: Option<Arc<Instance>>) {
        let index = self.index.names(file);
        for (at, u) in index.uses(range) {
            match u {
                Use::Through(k) => {
                    self.follow(k, index.prefix(*at));
                    if let Some(i) = &k.instance
                        && let Container::Decl(c) = &i.container
                    {
                        self.cycle(c.arena.unit());
                    }
                }
                Use::Nothing(unit) => {
                    // A body or architecture also sees what the clauses before
                    // its package or entity make visible (LRM 12.2, 12.4).
                    let primary = crate::resolve::unit_id(self.db, *unit).and_then(|i| {
                        crate::resolve::extended_unit(self.db, self.project, *unit, i.kind)
                    });
                    for u in std::iter::once(*unit).chain(primary) {
                        if !self.units.contains(&u) {
                            self.units.push(u);
                        }
                    }
                }
            }
        }
        self.targets(file, range, |search, at, t| match t {
            // A package here is the prefix of a name, which does not depend
            // on what else it declares.
            Target::Def(Def::Decl(k)) => {
                let kind = crate::ty::decl_kind(search.db, k);
                if !matches!(kind, Some(DeclKind::Package { .. })) {
                    let k = search.inside(k, through.as_ref());
                    search.follow(&k, index.prefix(at));
                }
            }
            // The generic map of a package instance, the context a context
            // reference names, and the configuration an instance is bound to.
            Target::Def(Def::Unit(u)) => {
                if search.on_cycle(file, range.start, *u) {
                    search.push(Place::Cycle(*u));
                }
                let kind = crate::resolve::unit_id(search.db, *u).map(|i| i.kind);
                if matches!(
                    kind,
                    Some(UnitKind::PackageInstance | UnitKind::Context | UnitKind::Configuration)
                ) {
                    search.unit(*u);
                }
            }
            _ => {}
        });
    }

    /// Look at what the warning that a name in a range has no value can be
    /// about: the package instance the name is seen through and the deferred
    /// constant it denotes.
    fn without_value(&mut self, file: SourceFile, range: &Range<usize>) {
        for (_, u) in self.index.names(file).uses(range) {
            if let Use::Through(k) = u
                && let Some(i) = &k.instance
            {
                self.container(&i.container);
            }
        }
        self.targets(file, range, |search, _, t| {
            if let Target::Def(Def::Decl(k)) = t
                && let Some(DeclKind::Constant { deferred: true }) =
                    crate::ty::decl_kind(search.db, k)
            {
                search.declaration(k, None);
            }
        });
    }

    /// Give the place of each name in a range and what it denotes to `look`.
    fn targets(
        &mut self,
        file: SourceFile,
        range: &Range<usize>,
        mut look: impl FnMut(&mut Self, usize, &Target),
    ) {
        let marks = crate::nav::file_marks(self.db, self.project, file);
        let from = marks
            .occurrences
            .partition_point(|o| o.range.start < range.start);
        marks.occurrences[from..]
            .iter()
            .take_while(|o| o.range.start < range.end)
            .filter(|o| !o.declaration)
            .flat_map(|o| o.targets.iter().map(|t| (o.range.start, t)))
            .for_each(|(at, t)| look(self, at, t));
    }

    /// Look at the context clause of a unit.
    fn context(&mut self, unit: UnitSource) {
        if let Some(node) = super::unit_node(self.db, unit)
            && let Some(whole) = node.parent()
        {
            let start = whole.text_range().start;
            self.text(unit.file, start..node.text_range().start, None);
        }
    }
}

/// The text of a design unit with its context clause.
fn whole_unit(db: &dyn Db, unit: UnitSource) -> Option<Range<usize>> {
    Some(super::unit_node(db, unit)?.parent()?.text_range())
}

fn table_of(db: &dyn Db, arena: Arena) -> Arc<Table> {
    let (file, ast, body) = crate::infer::split(arena);
    crate::resolve::table_query(db, file, ast, body)
}

/// The text of a declaration: of the whole statement or declaration that
/// declares it, or of its defining name.
fn declaration_range(db: &dyn Db, key: &DeclKey) -> Option<Range<usize>> {
    let unit = key.arena.unit();
    let d = table_of(db, key.arena).find(key)?;
    let src = match key.arena {
        Arena::Unit(_) => hir::item_tree(db, unit).decl(d).src,
        Arena::Body(b) => hir::body(db, b).locals.decl(d).src,
    };
    if let Src::Ast(node) = src {
        let map = crate::index::ast_id_map(db, unit.file);
        return Some(map.ptr(node)?.range.clone());
    }
    crate::resolve::decl_span(db, key).map(|s: Span| s.range)
}

/// The expressions of the declaration of an object.
struct ObjectParts {
    subtype: ExprId,
    /// The initial value or default.
    value: Option<ExprId>,
}

/// What `look` finds in the expressions of the declaration of an object.
fn object<T>(
    db: &dyn Db,
    key: &DeclKey,
    look: impl FnOnce(ObjectParts, &[Expr], &hir::SourceMap) -> Option<T>,
) -> Option<T> {
    let d = table_of(db, key.arena).find(key)?.0 as usize;
    let parts = |data: &DeclData| match data {
        DeclData::Object { subtype, init } => Some(ObjectParts {
            subtype: *subtype,
            value: *init,
        }),
        DeclData::File { subtype, .. } => Some(ObjectParts {
            subtype: *subtype,
            value: None,
        }),
        _ => None,
    };
    match key.arena {
        Arena::Unit(u) => {
            let (data, map) = hir::decl_exprs_with_source_map(db, u);
            look(parts(data.decls.get(d)?)?, &data.exprs, &map)
        }
        Arena::Body(b) => {
            let (body, map) = hir::body_with_source_map(db, b);
            look(parts(body.decl_data.get(d)?)?, &body.exprs, &map)
        }
    }
}

/// Whether the subtype indication of an object has a constraint.
fn constrained(db: &dyn Db, key: &DeclKey) -> bool {
    let found = object(db, key, |o, exprs, _| {
        match exprs.get(o.subtype.0 as usize)? {
            Expr::Subtype(s) => Some(s.constraint.is_some()),
            _ => None,
        }
    });
    found == Some(true)
}

/// The text of a part of the declaration of an object.
fn object_range(
    db: &dyn Db,
    key: &DeclKey,
    part: impl FnOnce(ObjectParts) -> Option<ExprId>,
) -> Option<Range<usize>> {
    object(db, key, |o, _, map| {
        let (start, end, _) = map.expr_node(part(o)?)?;
        Some(start..end)
    })
}

/// The text of the value of an attribute specification. The entities it
/// names are no part of what the value depends on.
fn specified_range(db: &dyn Db, key: &DeclKey) -> Option<Range<usize>> {
    if !matches!(
        crate::ty::decl_kind(db, key),
        Some(DeclKind::AttributeSpec { .. })
    ) {
        return None;
    }
    let d = table_of(db, key.arena).find(key)?.0 as usize;
    let value = |list: &[DeclData], map: &hir::SourceMap| match list.get(d)? {
        DeclData::AttributeSpec { value, .. } => map.expr_node(*value).map(|(s, e, _)| s..e),
        _ => None,
    };
    match key.arena {
        Arena::Unit(u) => {
            let (data, map) = hir::decl_exprs_with_source_map(db, u);
            value(&data.decls, &map)
        }
        Arena::Body(b) => {
            let (body, map) = hir::body_with_source_map(db, b);
            value(&body.decl_data, &map)
        }
    }
}
