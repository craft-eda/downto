//! The error behind something a design does not know.
//!
//! Evaluation says that it stopped, not which diagnostic says why. The
//! search starts at the declaration that is not known and follows the names
//! in it, as navigation resolves them, to the declarations it depends on,
//! nearest first. A name that is not visible because a context clause has an
//! error leads to that clause.
use super::Files;
use super::lower::Gap;
use crate::base::{Diagnostic, FastMap, FastSet, FileId, Severity, Span};
use crate::db::{Db, Project, SourceFile};
use crate::eval::{Stop, Why};
use crate::hir::{BodyId, DeclData, Src};
use crate::index::{UnitKind, UnitSource};
use crate::nav::Target;
use crate::resolve::{Arena, Container, DeclKey, Def, Res, Site, Table};
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;

/// The errors of a report, sorted by place.
pub struct Causes<'a> {
    db: &'a dyn Db,
    project: Project,
    errors: Vec<(SourceFile, &'a Diagnostic)>,
}

impl<'a> Causes<'a> {
    /// Look among the errors of `diagnostics`. Deviations the strict mode
    /// reports explain nothing: they change no value.
    pub fn new(files: &Files<'a>, diagnostics: &'a [(Arc<str>, Diagnostic)]) -> Self {
        let mut errors: Vec<(SourceFile, &Diagnostic)> = diagnostics
            .iter()
            .filter_map(|(_, d)| Some((*files.all.get(&d.span.source)?, d)))
            .filter(|(_, d)| {
                d.severity == Severity::Error && crate::base::strict::row(d.code).is_none()
            })
            .collect();
        errors.sort_by_key(|(_, d)| (d.span.source, d.span.range.start, d.span.range.end));
        Self {
            db: files.db,
            project: files.project,
            errors,
        }
    }

    /// The error that is the reason of `gap`, if one is.
    pub fn of(&self, gap: &Gap) -> Option<(SourceFile, &'a Diagnostic)> {
        let Gap::Stopped { key, stop, subtype } = gap else {
            return None;
        };
        // What the tool does not do stops evaluation without any error.
        let own_limit = matches!(
            stop,
            Stop::NotStatic(Why::Generic | Why::Limit | Why::Unsupported)
        );
        if own_limit || self.errors.is_empty() {
            return None;
        }
        let mut search = Search {
            db: self.db,
            project: self.project,
            queue: VecDeque::new(),
            seen: FastSet::default(),
            units: Vec::new(),
            instances: FastMap::default(),
        };
        let own = if *subtype {
            subtype_range(self.db, key)
        } else {
            None
        };
        search.declaration(key, own);
        if let Some(d) = self.nearest(&mut search) {
            return Some(d);
        }
        if !matches!(stop, Stop::Failed | Stop::NotStatic(Why::Typing)) {
            return None;
        }
        let mut next = 0;
        while let Some(&unit) = search.units.get(next) {
            next += 1;
            search.context(unit);
            if let Some(d) = self.nearest(&mut search) {
                return Some(d);
            }
        }
        None
    }

    /// The first error in the places of the search, nearest place first.
    fn nearest(&self, search: &mut Search<'_>) -> Option<(SourceFile, &'a Diagnostic)> {
        while let Some((file, range)) = search.queue.pop_front() {
            if let Some(d) = self.within(file.id(self.db), &range) {
                return Some(d);
            }
            search.names(file, &range);
        }
        None
    }

    fn within(&self, file: FileId, range: &Range<usize>) -> Option<(SourceFile, &'a Diagnostic)> {
        let from = self
            .errors
            .partition_point(|(_, d)| (d.span.source, d.span.range.start) < (file, range.start));
        self.errors[from..]
            .iter()
            .take_while(|(_, d)| d.span.source == file && d.span.range.start <= range.end)
            .find(|(_, d)| d.span.range.end <= range.end)
            .copied()
    }
}

struct Search<'a> {
    db: &'a dyn Db,
    project: Project,
    queue: VecDeque<(SourceFile, Range<usize>)>,
    seen: FastSet<(FileId, usize, usize)>,
    /// The design units of the places met, in that order.
    units: Vec<UnitSource>,
    /// What [`through`] gives for the files met, sorted by place.
    instances: FastMap<FileId, Arc<[(usize, Container)]>>,
}

impl Search<'_> {
    fn push(&mut self, file: SourceFile, range: Range<usize>) {
        if self.seen.insert((file.id(self.db), range.start, range.end)) {
            self.queue.push_back((file, range));
        }
    }

    /// Look at a declaration, or at `part` of it, and at the body of a subprogram or the full
    /// declaration of a deferred constant (LRM 4.8).
    fn declaration(&mut self, key: &DeclKey, part: Option<Range<usize>>) {
        let unit = key.arena.unit();
        if !self.units.contains(&unit) {
            self.units.push(unit);
        }
        if let Some(r) = part.or_else(|| declaration_range(self.db, key)) {
            self.push(unit.file, r);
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
            self.push(u.file, p.range.clone());
        }
    }

    fn unit(&mut self, unit: UnitSource) {
        if let Some(node) = super::unit_node(self.db, unit) {
            self.push(unit.file, node.text_range());
        }
    }

    /// Look at what the names in a range denote, and at the package
    /// instances they are seen through, which navigation leaves out.
    fn names(&mut self, file: SourceFile, range: &Range<usize>) {
        let instances = self.instances.entry(file.id(self.db)).or_insert_with(|| {
            let mut all = through(self.db, self.project, file);
            all.sort_by_key(|(at, _)| *at);
            all.into()
        });
        let instances = instances.clone();
        let from = instances.partition_point(|(at, _)| *at < range.start);
        for (_, c) in instances[from..]
            .iter()
            .take_while(|(at, _)| *at < range.end)
        {
            match c {
                Container::Unit(u) => self.unit(*u),
                Container::Decl(k) => self.declaration(k, None),
            }
        }
        let marks = crate::nav::file_marks(self.db, self.project, file);
        let from = marks
            .occurrences
            .partition_point(|o| o.range.start < range.start);
        for o in marks.occurrences[from..]
            .iter()
            .take_while(|o| o.range.start < range.end)
            .filter(|o| !o.declaration)
        {
            for t in &o.targets {
                match t {
                    Target::Def(Def::Decl(k)) => self.declaration(k, None),
                    // The generic map of a package instance, and the
                    // context a context reference names.
                    Target::Def(Def::Unit(u)) => {
                        let kind = crate::resolve::unit_id(self.db, *u).map(|i| i.kind);
                        if matches!(kind, Some(UnitKind::PackageInstance | UnitKind::Context)) {
                            self.unit(*u);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Look at the context clause of a unit.
    fn context(&mut self, unit: UnitSource) {
        if let Some(node) = super::unit_node(self.db, unit)
            && let Some(whole) = node.parent()
        {
            let start = whole.text_range().start;
            self.push(unit.file, start..node.text_range().start);
        }
    }
}

/// The package instance each name of a file is seen through, if any, with
/// the place of the name.
fn through(db: &dyn Db, project: Project, file: SourceFile) -> Vec<(usize, Container)> {
    let mut out = Vec::new();
    for s in crate::index::file_units(db, file).units() {
        for arena in crate::infer::arenas(db, UnitSource { file, ast: s.ast }) {
            let map = match arena {
                Arena::Unit(u) => crate::hir::decl_exprs_with_source_map(db, u).1,
                Arena::Body(b) => crate::hir::body_with_source_map(db, b).1,
            };
            for u in &crate::ty::narrowed(db, project, arena).uses {
                if let (Site::Expr(_, e), Res::Def(Def::Decl(k))) = (&u.site, &u.res)
                    && let Some(i) = &k.instance
                    && let Some((start, ..)) = map.expr_node(*e)
                {
                    out.push((start, i.container.clone()));
                }
            }
        }
    }
    out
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
