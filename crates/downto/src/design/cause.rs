//! The error behind something a design does not know.
//!
//! Evaluation says that it stopped, not which diagnostic says why. The
//! search starts at the declaration that is not known and follows the names
//! in it, as navigation resolves them, to the declarations it depends on,
//! nearest first. A name that is not visible because a context clause has an
//! error leads to that clause, and one that denotes nothing because packages
//! depend on each other to the error that says so.
use super::Files;
use super::lower::{Gap, Given, Lack, Origin};
use crate::base::{Diagnostic, FastMap, FastSet, FileId, Severity, Span};
use crate::db::{Db, Project, SourceFile};
use crate::eval::ops::code::NOT_ELABORATED;
use crate::eval::{Loc, Stop, Why};
use crate::hir::{BodyId, DeclData, DeclKind, ItemTree, Src, StmtId};
use crate::index::code::DEPENDENCY_CYCLE;
use crate::index::{UnitKind, UnitSource};
use crate::nav::Target;
use crate::resolve::{Arena, Container, DeclKey, Def, Res, Site, Table};
use crate::ty::{self, DeclTy};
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
    /// Why the generics and ports the unit in question is not given are not:
    /// the reason lies in the units that instantiate it.
    given: Rc<GivenCauses<'a>>,
}

/// The errors behind the generics and ports of a unit that the instance of
/// it does not give.
pub type GivenCauses<'a> = FastMap<DeclKey, Found<'a>>;

/// Diagnostics sorted by place.
struct Sorted<'a>(Vec<Found<'a>>);

/// A diagnostic and its file.
pub type Found<'a> = (SourceFile, &'a Diagnostic);

impl<'a> Sorted<'a> {
    fn new(mut list: Vec<Found<'a>>) -> Self {
        list.sort_by_key(|(_, d)| (d.span.source, d.span.range.start, d.span.range.end));
        Self(list)
    }

    /// The first one within a place.
    fn within(&self, file: FileId, range: &Range<usize>) -> Option<Found<'a>> {
        self.find(file, range, |_| true)
    }

    /// The first one within a place that is `such`.
    fn find(
        &self,
        file: FileId,
        range: &Range<usize>,
        such: impl Fn(&Diagnostic) -> bool,
    ) -> Option<Found<'a>> {
        let from = self
            .0
            .partition_point(|(_, d)| (d.span.source, d.span.range.start) < (file, range.start));
        self.0[from..]
            .iter()
            .take_while(|(_, d)| d.span.source == file && d.span.range.start <= range.end)
            .find(|(_, d)| d.span.range.end <= range.end && such(d))
            .copied()
    }
}

impl<'a> Causes<'a> {
    /// Look among the errors of `diagnostics`. Deviations the strict mode
    /// reports explain nothing: they change no value.
    pub fn new(files: &'a Files<'a>, diagnostics: &'a [(Arc<str>, Diagnostic)]) -> Self {
        let those = |f: fn(&Diagnostic) -> bool| {
            let placed = diagnostics
                .iter()
                .filter(|(_, d)| f(d))
                .filter_map(|(_, d)| Some((*files.all.get(&d.span.source)?, d)));
            Sorted::new(placed.collect())
        };
        Self {
            db: files.db,
            project: files.project,
            files: &files.all,
            errors: those(|d| {
                d.severity == Severity::Error && crate::base::strict::row(d.code).is_none()
            }),
            stops: those(|d| d.code == NOT_ELABORATED),
            given: Rc::default(),
        }
    }

    /// Take what the instance of the unit in question does not give it for
    /// what follows. An instance gives something to most units whose gaps
    /// have the same reason wherever the unit is instantiated.
    pub fn enter(&mut self, given: Rc<GivenCauses<'a>>) {
        self.given = given;
    }

    /// Enter a unit its instance does not give `given`, and return this with
    /// what the maps of the `blocks` of the unit do not give these.
    pub fn enter_blocks(
        &mut self,
        given: GivenCauses<'a>,
        blocks: &[Given],
    ) -> Rc<GivenCauses<'a>> {
        self.given = Rc::new(given);
        // A block comes after the one around it, which gives it its actuals.
        for b in blocks {
            let more = self.given(b);
            if !more.is_empty() {
                Rc::make_mut(&mut self.given).extend(more);
            }
        }
        self.given.clone()
    }

    /// Whether the reasons depend on the instance of the unit.
    pub fn depend_on_instance(&self) -> bool {
        !self.given.is_empty()
    }

    /// The errors behind what the statement `g` of the unit in question does
    /// not give its unit or block.
    pub fn given(&self, g: &Given) -> GivenCauses<'a> {
        if self.errors.0.is_empty() {
            return FastMap::default();
        }
        let of = |l: &Lack| Some((l.key.clone(), self.lack(g.arena, g.stmt, l)?));
        g.lacks.iter().filter_map(of).collect()
    }

    fn lack(&self, arena: Arena, stmt: StmtId, l: &Lack) -> Option<Found<'a>> {
        let file = arena.unit().file;
        let found = match &l.from {
            None => None,
            Some(Origin::Actual(x)) => self.stopped(l.stop, |search| {
                if let Some(r) = crate::elab::place(self.db, arena, Loc::Expr(*x)) {
                    search.text(file, r);
                }
            }),
            Some(Origin::Local(k)) => self.stopped(l.stop, |s| s.declaration(k, None)),
        };
        if found.is_some() {
            return found;
        }
        // An error in the map itself: the association is not what it says.
        let places = l.map.iter();
        let places = places.filter_map(|x| crate::elab::place(self.db, arena, Loc::Expr(*x)));
        let map = places.reduce(|a, b| a.start.min(b.start)..a.end.max(b.end));
        let id = file.id(self.db);
        let map = map.and_then(|r| self.errors.within(id, &r));
        let bound = || {
            l.bindings.iter().find_map(|(arena, at)| {
                let r = crate::elab::place(self.db, *arena, *at)?;
                self.errors.within(arena.unit().file.id(self.db), &r)
            })
        };
        map.or_else(bound).or_else(|| {
            if own_limit(l.stop) {
                return None;
            }
            let r = crate::elab::place(self.db, arena, Loc::Stmt(stmt))?;
            self.errors.within(id, &r)
        })
    }

    /// The error that is the reason of `gap`, if one is.
    pub fn of(&self, gap: &Gap) -> Option<(SourceFile, &'a Diagnostic)> {
        if self.errors.0.is_empty() {
            return None;
        }
        match gap {
            Gap::Open | Gap::Unsupported(_) => None,
            Gap::Denoted(key) => self.given.get(key).copied(),
            Gap::Stopped {
                key,
                stop,
                subtype,
                instance,
            } => {
                let part = match subtype {
                    true => subtype_range(self.db, key),
                    false => None,
                };
                let found = self.stopped(*stop, |search| {
                    if let Some((arena, _, Some(x))) = instance
                        && let Some(r) = crate::elab::place(self.db, *arena, Loc::Expr(*x))
                    {
                        search.text(arena.unit().file, r);
                    }
                    search.declaration(key, part.clone());
                    // What it is seen through gives it the generics.
                    if let Some(i) = &key.instance {
                        search.container(&i.container);
                    }
                });
                let found = found.or_else(|| self.type_mark(key, *stop).filter(|_| *subtype));
                found.or_else(|| {
                    let (arena, stmt, _) = instance.filter(|_| !own_limit(*stop))?;
                    let range = crate::elab::place(self.db, arena, Loc::Stmt(stmt))?;
                    self.errors.within(arena.unit().file.id(self.db), &range)
                })
            }
            Gap::Read { at, within, stop } => {
                let found = self.stopped(*stop, |search| {
                    for (arena, at) in at {
                        // One of several architectures of the same name.
                        if *at == Loc::Region(ItemTree::ROOT) {
                            search.unit(arena.unit());
                        }
                        if let Some(r) = crate::elab::place(self.db, *arena, *at) {
                            search.text(arena.unit().file, r);
                        }
                    }
                });
                found.or_else(|| {
                    let (arena, _) = at.first()?;
                    let stmt = (*within).filter(|_| !own_limit(*stop))?;
                    let range = crate::elab::place(self.db, *arena, Loc::Stmt(stmt))?;
                    self.errors.within(arena.unit().file.id(self.db), &range)
                })
            }
            Gap::Binding { arena, at } => {
                let range = crate::elab::place(self.db, *arena, *at)?;
                self.errors.within(arena.unit().file.id(self.db), &range)
            }
            Gap::Reported { arena, at, code } => {
                let range = crate::elab::place(self.db, *arena, *at)?;
                let file = arena.unit().file.id(self.db);
                self.errors.find(file, &range, |d| d.code == *code)
            }
            Gap::Limit { deep, arena, at } => {
                use crate::elab::code::{DEPTH, INSTANCES, WITHHELD};
                let code = if *deep { DEPTH } else { INSTANCES };
                let range = crate::elab::place(self.db, *arena, *at)?;
                let file = arena.unit().file.id(self.db);
                let here = self.errors.find(file, &range, |d| d.code == code);
                // Only so many of the instances beyond the depth have a
                // report of their own, and only the first one beyond the
                // number of instances has.
                let any = |code: &str| self.errors.0.iter().find(|(_, d)| d.code == code).copied();
                here.or_else(|| any(WITHHELD).filter(|_| *deep))
                    .or_else(|| any(code))
            }
        }
    }

    /// An error in the declaration of the type mark of the object `key`: it
    /// has no subtype then, whatever else its constraint lacks.
    fn type_mark(&self, key: &DeclKey, stop: Stop) -> Option<Found<'a>> {
        if own_limit(stop) {
            return None;
        }
        let DeclTy::Object(s) = ty::decl_type(self.db, self.project, key) else {
            return None;
        };
        let mark = s.mark?;
        let range = declaration_range(self.db, &mark)?;
        self.errors
            .within(mark.arena.unit().file.id(self.db), &range)
    }

    /// The error that is the reason evaluation stopped, from the places
    /// `start` adds to a search on.
    fn stopped(&self, stop: Stop, start: impl Fn(&mut Search<'a>)) -> Option<Found<'a>> {
        // What the tool does not do stops evaluation without any error, but
        // for one behind what the unit is not given.
        if own_limit(stop) {
            if self.given.is_empty() {
                return None;
            }
            let mut search = self.search();
            start(&mut search);
            return nearest(&mut search, |p| match p {
                Place::Given(k) => self.given.get(k).copied(),
                _ => None,
            });
        }
        // What gives something no value has a warning where it is read. An
        // error on the way there did not stop the evaluation.
        let warned = matches!(
            stop,
            Stop::NotStatic(
                Why::DeferredConstant | Why::Cycle | Why::Local | Why::Endless | Why::Instance
            )
        );
        if warned && !self.stops.0.is_empty() {
            let mut search = self.search();
            start(&mut search);
            if let Some(d) = nearest(&mut search, |p| self.at(&self.stops, p)) {
                return self.behind(d);
            }
        }
        let mut search = self.search();
        start(&mut search);
        if let Some(d) = nearest(&mut search, |p| self.error(p)) {
            return Some(d);
        }
        let mut next = 0;
        while let Some(&unit) = search.units.get(next) {
            next += 1;
            search.context(unit);
            if let Some(d) = nearest(&mut search, |p| self.error(p)) {
                return Some(d);
            }
        }
        None
    }

    /// The error that is the reason of the warning `stop`, if one is: at the
    /// name read, as where a deferred constant is named too early, or in what
    /// has no value there, as a constant without a full declaration or an
    /// instance of the package around it, or behind another such warning.
    fn behind(&self, mut stop: Found<'a>) -> Option<Found<'a>> {
        let mut search = self.search();
        loop {
            let (file, read) = self.read(stop)?;
            if let Some(d) = self.errors.within(file.id(self.db), &read) {
                return Some(d);
            }
            search.queue.clear();
            search.without_value(file, &read);
            let places: Vec<Place> = search.queue.drain(..).collect();
            if let Some(d) = places.iter().find_map(|p| self.error(p)) {
                return Some(d);
            }
            stop = places.iter().find_map(|p| self.at(&self.stops, p))?;
        }
    }

    /// Where the warning `stop` read something without a value: a warning in a
    /// call or a package instance is at that and notes the place of the name.
    fn read(&self, (file, stop): Found<'a>) -> Option<(SourceFile, Range<usize>)> {
        match stop.related.first() {
            Some((span, _)) => Some((*self.files.get(&span.source)?, span.range.clone())),
            None => Some((file, stop.span.range.clone())),
        }
    }

    fn search(&self) -> Search<'a> {
        Search::new(self.db, self.project, self.given.clone())
    }

    /// The error of a place.
    fn error(&self, place: &Place) -> Option<Found<'a>> {
        match place {
            Place::Text(..) => self.at(&self.errors, place),
            Place::Given(k) => self.given.get(k).copied(),
            Place::Cycle(unit) => {
                let peers =
                    crate::resolve::cycle_peers_query(self.db, self.project, unit.file, unit.ast);
                std::iter::once(unit).chain(peers.iter()).find_map(|u| {
                    let range = whole_unit(self.db, *u)?;
                    let id = u.file.id(self.db);
                    self.errors
                        .0
                        .iter()
                        .find(|(_, d)| {
                            d.code == DEPENDENCY_CYCLE
                                && d.span.source == id
                                && range.start <= d.span.range.start
                                && d.span.range.end <= range.end
                        })
                        .copied()
                })
            }
        }
    }

    fn at(&self, list: &Sorted<'a>, place: &Place) -> Option<Found<'a>> {
        match place {
            Place::Text(file, range) => list.within(file.id(self.db), range),
            Place::Cycle(_) | Place::Given(_) => None,
        }
    }
}

/// Whether evaluation stopped at what the tool does not do.
fn own_limit(stop: Stop) -> bool {
    matches!(
        stop,
        Stop::NotStatic(Why::Generic | Why::Limit | Why::Unsupported)
    )
}

/// What `look` finds in the places of the search, nearest place first.
fn nearest<'a>(
    search: &mut Search<'_>,
    look: impl Fn(&Place) -> Option<Found<'a>>,
) -> Option<Found<'a>> {
    while let Some(place) = search.queue.pop_front() {
        if let Some(d) = look(&place) {
            return Some(d);
        }
        if let Place::Text(file, range) = place {
            search.names(file, &range);
        }
    }
    None
}

/// Where the error behind something can be.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Place {
    /// A text, and what its names denote.
    Text(SourceFile, Range<usize>),
    /// The report that a unit depends on itself through others.
    Cycle(UnitSource),
    /// The instance of the unit in question, which does not give it this.
    Given(DeclKey),
}

struct Search<'a> {
    db: &'a dyn Db,
    project: Project,
    given: Rc<GivenCauses<'a>>,
    queue: VecDeque<Place>,
    seen: FastSet<Place>,
    /// The design units with a name met that denotes nothing, in that order:
    /// a context clause with an error can be why.
    units: Vec<UnitSource>,
    /// What [`uses`] gives for the files met, sorted by place.
    uses: FastMap<FileId, Arc<[(usize, Use)]>>,
}

impl<'a> Search<'a> {
    fn new(db: &'a dyn Db, project: Project, given: Rc<GivenCauses<'a>>) -> Self {
        Self {
            db,
            project,
            given,
            queue: VecDeque::new(),
            seen: FastSet::default(),
            units: Vec::new(),
            uses: FastMap::default(),
        }
    }

    fn push(&mut self, place: Place) {
        if self.seen.insert(place.clone()) {
            self.queue.push_back(place);
        }
    }

    fn text(&mut self, file: SourceFile, range: Range<usize>) {
        self.push(Place::Text(file, range));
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

    /// Look at a declaration, or at `part` of it, and at the body of a subprogram or the full
    /// declaration of a deferred constant (LRM 4.8).
    fn declaration(&mut self, key: &DeclKey, part: Option<Range<usize>>) {
        if self.given.contains_key(key) {
            self.push(Place::Given(key.clone()));
        }
        let unit = key.arena.unit();
        if let Some(r) = part.or_else(|| declaration_range(self.db, key)) {
            self.text(unit.file, r);
        }
        let plain = key.uninstantiated();
        // The query gives a constant that is not deferred itself.
        if let Some((arena, d)) =
            crate::eval::deferred_full_query(self.db, self.project, plain.clone())
            && let Some(full) = table_of(self.db, arena).key(d)
            && *full != plain
        {
            self.declaration(full, None);
        }
        if let Some(BodyId::Subprogram(u, ast)) =
            crate::ir::subprogram_body_query(self.db, self.project, plain)
            && let Some(p) = crate::index::ast_id_map(self.db, u.file).ptr(ast)
        {
            self.text(u.file, p.range.clone());
        }
    }

    fn unit(&mut self, unit: UnitSource) {
        if let Some(node) = super::unit_node(self.db, unit) {
            self.text(unit.file, node.text_range());
        }
    }

    /// Look at the instantiation of a package.
    fn container(&mut self, c: &Container) {
        match c {
            Container::Unit(u) => self.unit(*u),
            Container::Decl(k) => self.declaration(k, None),
        }
    }

    /// What navigation does not tell of the names in a range.
    fn uses(&mut self, file: SourceFile, range: &Range<usize>) -> Vec<Use> {
        let all = self.uses.entry(file.id(self.db)).or_insert_with(|| {
            let mut all = uses(self.db, self.project, file);
            all.sort_by_key(|(at, _)| *at);
            all.into()
        });
        let from = all.partition_point(|(at, _)| *at < range.start);
        let within = all[from..].iter().take_while(|(at, _)| *at < range.end);
        within.map(|(_, u)| u.clone()).collect()
    }

    /// Look at what the names in a range denote, and at the package
    /// instances they are seen through, which navigation leaves out. Take
    /// note of the units with names that denote nothing.
    fn names(&mut self, file: SourceFile, range: &Range<usize>) {
        for u in self.uses(file, range) {
            match u {
                Use::Through(c) => {
                    self.container(&c);
                    if let Container::Decl(k) = &c {
                        self.cycle(k.arena.unit());
                    }
                }
                Use::Nothing(unit) => {
                    // A body or architecture also sees what the clauses before
                    // its package or entity make visible (LRM 12.2, 12.4).
                    let primary = crate::resolve::unit_id(self.db, unit).and_then(|i| {
                        crate::resolve::extended_unit(self.db, self.project, unit, i.kind)
                    });
                    for u in std::iter::once(unit).chain(primary) {
                        if !self.units.contains(&u) {
                            self.units.push(u);
                        }
                    }
                }
            }
        }
        self.targets(file, range, |search, t| match t {
            // A package here is the prefix of a name, which does not depend
            // on what else it declares.
            Target::Def(Def::Decl(k)) => {
                let kind = crate::ty::decl_kind(search.db, k);
                if !matches!(kind, Some(DeclKind::Package { .. })) {
                    search.declaration(k, None);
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
        for u in self.uses(file, range) {
            if let Use::Through(c) = u {
                self.container(&c);
            }
        }
        self.targets(file, range, |search, t| {
            if let Target::Def(Def::Decl(k)) = t
                && let Some(DeclKind::Constant { deferred: true }) =
                    crate::ty::decl_kind(search.db, k)
            {
                search.declaration(k, None);
            }
        });
    }

    /// Give what each name in a range denotes to `look`.
    fn targets(
        &mut self,
        file: SourceFile,
        range: &Range<usize>,
        mut look: impl FnMut(&mut Self, &Target),
    ) {
        let marks = crate::nav::file_marks(self.db, self.project, file);
        let from = marks
            .occurrences
            .partition_point(|o| o.range.start < range.start);
        marks.occurrences[from..]
            .iter()
            .take_while(|o| o.range.start < range.end)
            .filter(|o| !o.declaration)
            .flat_map(|o| &o.targets)
            .for_each(|t| look(self, t));
    }

    /// Look at the context clause of a unit.
    fn context(&mut self, unit: UnitSource) {
        if let Some(node) = super::unit_node(self.db, unit)
            && let Some(whole) = node.parent()
        {
            let start = whole.text_range().start;
            self.text(unit.file, start..node.text_range().start);
        }
    }
}

/// What navigation does not tell of a name.
#[derive(Debug, Clone)]
enum Use {
    /// The package instance the name is seen through.
    Through(Container),
    /// The name, in this unit, denotes nothing.
    Nothing(UnitSource),
}

/// The names of a file seen through a package instance and those that
/// denote nothing, with their places.
fn uses(db: &dyn Db, project: Project, file: SourceFile) -> Vec<(usize, Use)> {
    let mut out = Vec::new();
    for s in crate::index::file_units(db, file).units() {
        let unit = UnitSource { file, ast: s.ast };
        for arena in crate::infer::arenas(db, unit) {
            let map = match arena {
                Arena::Unit(u) => crate::hir::decl_exprs_with_source_map(db, u).1,
                Arena::Body(b) => crate::hir::body_with_source_map(db, b).1,
            };
            for u in &crate::ty::narrowed(db, project, arena).uses {
                let what = match &u.res {
                    Res::Def(Def::Decl(k)) => {
                        let instance = k.instance.as_ref();
                        instance.map(|i| Use::Through(i.container.clone()))
                    }
                    Res::Unresolved => Some(Use::Nothing(unit)),
                    _ => None,
                };
                if let (Site::Expr(_, e), Some(what)) = (&u.site, what)
                    && let Some((start, ..)) = map.expr_node(*e)
                {
                    out.push((start, what));
                }
            }
        }
    }
    out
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
    if let Arena::Unit(_) = key.arena {
        let table = table_of(db, key.arena);
        let tree = crate::hir::item_tree(db, unit);
        if let Src::Ast(node) = tree.decl(table.find(key)?).src {
            let map = crate::index::ast_id_map(db, unit.file);
            return Some(map.ptr(node)?.range.clone());
        }
    }
    crate::resolve::decl_span(db, key).map(|s: Span| s.range)
}

/// The text of the subtype indication of an interface object.
fn subtype_range(db: &dyn Db, key: &DeclKey) -> Option<Range<usize>> {
    let d = table_of(db, key.arena).find(key)?;
    let (exprs, map) = crate::hir::decl_exprs_with_source_map(db, key.arena.unit());
    let DeclData::Object { subtype, .. } = exprs.decls.get(d.0 as usize)? else {
        return None;
    };
    let (start, end, _) = map.expr_node(*subtype)?;
    Some(start..end)
}
