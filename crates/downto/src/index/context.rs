//! Context clauses and context declarations resolved to the unit level, and
//! the units each design unit depends on.
use super::units::{ContextItem, Expect, Seg, UnitLookup, UnitStub, file_units, lookup_unit};
use super::{Issue, Loc, Site, UnitId, UnitKind, UnitSource, code};
use crate::base::Name;
use crate::db::{Db, Project, StdLibraries};
use std::collections::BTreeSet;
use std::sync::Arc;

/// One dependency of a unit, with the site that introduces it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Dep {
    Unit(UnitId, UnitSource, Site),
    /// A unit missing from a library the host declared external.
    External(Name, Name),
}

/// The resolved context of one design unit.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// Visible library names, WORK included, and STD except in a context
    /// declaration.
    pub libraries: BTreeSet<Name>,
    /// Direct dependencies in the order of their first reference.
    pub deps: Vec<Dep>,
    /// The entity a configuration configures or the package an instantiation
    /// instantiates, when it resolves.
    pub target: Option<UnitId>,
    /// Architectures named by entity aspects and direct instantiations, with
    /// whether each exists. They are bound at elaboration and impose no
    /// analysis order (LRM 13.5), so they are neither dependencies nor
    /// diagnosed here.
    pub binds: Vec<(UnitId, bool)>,
    /// STD.STANDARD, which every design unit other than a context
    /// declaration and STANDARD itself uses implicitly (LRM 13.2), when it
    /// resolves or its library is external.
    pub implicit: Option<Dep>,
    /// The unit needs STD.STANDARD and the project has none. The report
    /// diagnoses this once per project.
    pub standard_missing: bool,
    /// The kind of the unit named STANDARD in library STD when it is not a
    /// package. The report diagnoses this once per project.
    pub standard_kind: Option<UnitKind>,
    pub issues: Vec<Issue>,
}

struct Resolver<'a> {
    db: &'a dyn Db,
    project: Project,
    root: UnitSource,
    /// The library WORK denotes for the items being applied.
    work: Name,
    external: Vec<Name>,
    libraries: BTreeSet<Name>,
    /// Units made visible by `use library.unit`, by name, with the clause.
    used: Vec<(Name, UnitId, UnitSource, Site)>,
    /// Libraries made visible by `use library.all`, with the clause.
    used_all: Vec<(Name, Site)>,
    /// While a use clause is applied, how many of `used` and `used_all`
    /// precede it: the scope of a use clause starts after the clause (LRM
    /// 12.4), so its names do not see one another.
    before_clause: Option<(usize, usize)>,
    /// An earlier use clause selected a member or `all` from a library unit,
    /// so a later prefix may denote a declaration the index does not track.
    selected_members: bool,
    /// The unit whose context items are being applied.
    current: UnitSource,
    deps: Vec<Dep>,
    issues: Vec<Issue>,
    /// Context declarations being expanded, outermost first.
    stack: Vec<UnitSource>,
    expanded: Vec<UnitSource>,
    /// Report problems: false while expanding a referenced context, whose own
    /// context_of reports them.
    report: bool,
    in_context_declaration: bool,
    /// The root's reference whose expansion is in progress.
    cycle_site: Option<Loc>,
}

/// What a library-or-unit prefix denotes.
enum Prefix {
    Library(Name),
    Unit(UnitId, UnitSource),
    /// Possibly a declaration inside a library unit, which name resolution
    /// resolves.
    Deferred,
    Invisible,
}

impl Resolver<'_> {
    fn issue(&mut self, code: &'static str, loc: Loc, message: String) {
        self.issue_with(code, loc, message, Vec::new());
    }

    fn issue_with(
        &mut self,
        code: &'static str,
        loc: Loc,
        message: String,
        related: Vec<(Site, String)>,
    ) {
        if self.report {
            self.issues.push(Issue {
                code,
                site: Site {
                    unit: self.root,
                    loc,
                },
                message,
                related,
            });
        }
    }

    /// The distinct units a simple name may denote through use clauses, each
    /// with the clause that first makes it visible.
    fn candidates(&self, name: &Name, expect: Expect) -> Vec<(UnitId, UnitSource, Site)> {
        let mut found: Vec<(UnitId, UnitSource, Site)> = Vec::new();
        let mut add = |id: UnitId, source: UnitSource, site: Site| {
            if !found.iter().any(|(_, s, _)| *s == source) {
                found.push((id, source, site));
            }
        };
        let (used, used_all) =
            (self.before_clause).unwrap_or((self.used.len(), self.used_all.len()));
        for (n, id, source, site) in &self.used[..used] {
            if n == name && expect.accepts(id.kind) {
                add(id.clone(), *source, *site);
            }
        }
        for (lib, site) in &self.used_all[..used_all] {
            if let UnitLookup::Found(id, source) = self.lookup(lib, expect, name, None) {
                add(id, source, *site);
            }
        }
        found
    }

    /// The unit a simple name denotes through use clauses. Two different
    /// units hide each other (LRM 12.4): the name denotes neither and the
    /// reference is diagnosed. `Err` reports that ambiguity.
    fn use_visible(
        &mut self,
        name: &Name,
        expect: Expect,
        loc: Loc,
    ) -> Result<Option<(UnitId, UnitSource)>, ()> {
        let mut found = self.candidates(name, expect);
        match found.len() {
            0 => Ok(None),
            1 => {
                let (id, source, _) = found.remove(0);
                self.dep(id.clone(), source, loc);
                Ok(Some((id, source)))
            }
            _ => {
                let units: Vec<String> = found.iter().map(|(id, _, _)| id.to_string()).collect();
                let related = found
                    .iter()
                    .map(|(id, _, site)| (*site, format!("{id} is made visible here")))
                    .collect();
                self.issue_with(
                    code::AMBIGUOUS_UNIT,
                    loc,
                    format!(
                        "{name} is made visible by more than one use clause: {}",
                        units.join(", ")
                    ),
                    related,
                );
                Err(())
            }
        }
    }

    fn here(&self, loc: Loc) -> Site {
        Site {
            unit: self.current,
            loc,
        }
    }

    fn dep(&mut self, id: UnitId, source: UnitSource, loc: Loc) {
        if self.report
            && !self
                .deps
                .iter()
                .any(|d| matches!(d, Dep::Unit(_, s, _) if *s == source))
        {
            self.deps.push(Dep::Unit(
                id,
                source,
                Site {
                    unit: self.root,
                    loc,
                },
            ));
        }
    }

    fn lookup(
        &self,
        library: &Name,
        expect: Expect,
        name: &Name,
        arch: Option<&Name>,
    ) -> UnitLookup {
        lookup_unit(
            self.db,
            self.project,
            library.clone(),
            expect,
            name.clone(),
            arch.cloned(),
        )
    }

    /// Resolve and record a reference; returns the unit when found.
    fn resolve(
        &mut self,
        library: &Name,
        expect: Expect,
        name: &Name,
        arch: Option<&Name>,
        loc: Loc,
    ) -> Option<(UnitId, UnitSource)> {
        let shown = match arch {
            Some(a) => format!("{library}.{name}({a})"),
            None => format!("{library}.{name}"),
        };
        match self.lookup(library, expect, name, arch) {
            UnitLookup::Found(id, source) => {
                self.dep(id.clone(), source, loc);
                return Some((id, source));
            }
            UnitLookup::Missing if self.external.contains(library) => {
                if self.report {
                    let dep = Dep::External(library.clone(), name.clone());
                    if !self.deps.contains(&dep) {
                        self.deps.push(dep);
                    }
                }
            }
            UnitLookup::Missing => {
                let what = if expect == Expect::Architecture {
                    "architecture"
                } else {
                    "design unit"
                };
                self.issue(code::MISSING_UNIT, loc, format!("no {what} {shown}"));
            }
            UnitLookup::Ambiguous(_) => {
                self.issue(
                    code::AMBIGUOUS_UNIT,
                    loc,
                    format!("reference to ambiguous design unit {shown}"),
                );
            }
            UnitLookup::WrongKind(kind) => {
                self.issue(
                    code::WRONG_KIND,
                    loc,
                    format!(
                        "{shown} is {} {}, expected {}",
                        article(kind),
                        kind.word(),
                        expect.word()
                    ),
                );
            }
        }
        None
    }

    /// The library a name denotes as the prefix of a selected name.
    fn library(&mut self, name: &Name, loc: Loc) -> Option<Name> {
        if name.as_str() == "work" {
            if self.in_context_declaration {
                self.issue(
                    code::WORK_IN_CONTEXT,
                    loc,
                    "a context declaration cannot refer to library WORK".to_owned(),
                );
            }
            return Some(self.work.clone());
        }
        if self.libraries.contains(name) {
            return Some(name.clone());
        }
        self.issue(
            code::LIBRARY_NOT_VISIBLE,
            loc,
            format!("library {name} is not visible here"),
        );
        None
    }

    /// What the first segment of a use clause of `len` segments denotes;
    /// `whole` locates the entire selected name.
    fn prefix(&mut self, name: &Name, len: usize, loc: Loc, whole: Loc) -> Prefix {
        if name.as_str() == "work" || self.libraries.contains(name) {
            return match self.library(name, loc) {
                Some(lib) => Prefix::Library(lib),
                None => Prefix::Invisible,
            };
        }
        if self.selected_members {
            // A member of a selected unit may be a homograph of any library
            // unit visible here, so record each as a potential dependency
            // and leave visibility and diagnostics to name resolution.
            for (id, source, _) in self.candidates(name, Expect::Primary) {
                self.dep(id, source, whole);
            }
            return Prefix::Deferred;
        }
        match self.use_visible(name, Expect::Primary, whole) {
            Ok(Some((id, source))) => return Prefix::Unit(id, source),
            Ok(None) => {}
            Err(()) => return Prefix::Invisible,
        }
        // `L.U.x` can only start with a library; a shorter name may as well
        // name a package, so it is not called a library.
        let message = if len > 2 {
            format!("library {name} is not visible here")
        } else {
            format!("{name} is not visible in a context clause")
        };
        self.issue(code::LIBRARY_NOT_VISIBLE, loc, message);
        Prefix::Invisible
    }

    fn apply_items(&mut self, source: UnitSource, stub: &UnitStub) {
        let saved = std::mem::replace(&mut self.current, source);
        self.apply_context_items(stub);
        self.current = saved;
    }

    fn apply_context_items(&mut self, stub: &UnitStub) {
        for (item_index, item) in stub.context.iter().enumerate() {
            let at = |name: usize, seg: u32| Loc::Context {
                item: item_index as u32,
                name: name as u32,
                seg,
            };
            match item {
                ContextItem::Library(names) => {
                    for (i, name) in names.iter().enumerate() {
                        let Some(name) = name else { continue };
                        if name.as_str() == "work" {
                            if self.in_context_declaration {
                                self.issue(
                                    code::WORK_IN_CONTEXT,
                                    at(i, 0),
                                    "a context declaration cannot refer to library WORK".to_owned(),
                                );
                            }
                            continue;
                        }
                        self.libraries.insert(name.clone());
                    }
                }
                ContextItem::Use(paths) => {
                    self.before_clause = Some((self.used.len(), self.used_all.len()));
                    for (i, segs) in paths.iter().enumerate() {
                        if let Some(segs) = segs {
                            self.use_clause(segs, |seg| at(i, seg));
                        }
                    }
                    self.before_clause = None;
                }
                ContextItem::Context(paths) => {
                    for (i, segs) in paths.iter().enumerate() {
                        if let Some(segs) = segs {
                            self.context_reference(segs, |seg| at(i, seg));
                        }
                    }
                }
            }
        }
    }

    fn use_clause(&mut self, segs: &[Seg], at: impl Fn(u32) -> Loc) {
        let Some(Seg::Name(first)) = segs.first() else {
            return;
        };
        match self.prefix(first, segs.len(), at(0), at(Loc::WHOLE)) {
            Prefix::Library(lib) => match segs.get(1) {
                Some(Seg::Name(unit)) if segs.len() > 2 => {
                    self.selected_members = true;
                    if let Some((id, source)) =
                        self.resolve(&lib, Expect::PackageLike, unit, None, at(1))
                    {
                        let site = self.here(at(1));
                        self.used.push((unit.clone(), id, source, site));
                    }
                }
                Some(Seg::All) => {
                    if !self.used_all.iter().any(|(l, _)| *l == lib) {
                        let site = self.here(at(Loc::WHOLE));
                        self.used_all.push((lib, site));
                    }
                }
                Some(Seg::Name(unit)) => {
                    if let Some((id, source)) =
                        self.resolve(&lib, Expect::Primary, unit, None, at(1))
                    {
                        let site = self.here(at(1));
                        self.used.push((unit.clone(), id, source, site));
                    }
                }
                _ => {}
            },
            // Selecting from a visible unit: `use pkg.all` after `use lib.pkg`.
            Prefix::Unit(id, source) => {
                if !matches!(id.kind, UnitKind::Package | UnitKind::PackageInstance) {
                    self.issue(
                        code::WRONG_KIND,
                        at(Loc::WHOLE),
                        format!(
                            "{id} is {} {}, expected a package",
                            article(id.kind),
                            id.kind.word()
                        ),
                    );
                }
                if segs.len() > 1 {
                    self.selected_members = true;
                }
                self.dep(id, source, at(0));
            }
            Prefix::Deferred => {
                if segs.len() > 1 {
                    self.selected_members = true;
                }
            }
            Prefix::Invisible => {}
        }
    }

    fn context_reference(&mut self, segs: &[Seg], at: impl Fn(u32) -> Loc) {
        let [Seg::Name(lib), Seg::Name(name)] = segs else {
            return;
        };
        let Some(lib) = self.library(lib, at(0)) else {
            return;
        };
        let Some((id, source)) = self.resolve(&lib, Expect::Context, name, None, at(1)) else {
            return;
        };
        if self.stack.contains(&source) {
            // Only a cycle through the root is reported here; any other is
            // reported by the context_of of a context declaration on it.
            // Report once per cycle: at the context declaration that sorts
            // first by library and name.
            let first = self.stack.iter().map(|s| self.key(*s)).min();
            if self.stack.first() == Some(&self.root) && first == Some(self.key(self.root)) {
                let mut chain: Vec<String> = self.stack.iter().map(|s| self.describe(*s)).collect();
                chain.push(id.to_string());
                self.issues.push(Issue {
                    code: code::CONTEXT_CYCLE,
                    site: Site {
                        unit: self.root,
                        loc: self.cycle_site.unwrap_or(at(1)),
                    },
                    message: format!("context reference cycle: {}", chain.join(" -> ")),
                    related: Vec::new(),
                });
            }
            return;
        }
        if self.expanded.contains(&source) {
            return;
        }
        self.expanded.push(source);
        let Some(stub) = file_units(self.db, source.file).get(source.ast).cloned() else {
            return;
        };
        let saved = (
            std::mem::replace(&mut self.work, source.file.library(self.db)),
            std::mem::replace(&mut self.report, false),
            std::mem::replace(&mut self.in_context_declaration, false),
            self.cycle_site,
        );
        if saved.1 {
            self.cycle_site = Some(at(1));
        }
        self.stack.push(source);
        self.apply_items(source, &stub);
        self.stack.pop();
        (
            self.work,
            self.report,
            self.in_context_declaration,
            self.cycle_site,
        ) = saved;
    }

    fn key(&self, source: UnitSource) -> (Name, Option<Name>) {
        let name = file_units(self.db, source.file)
            .get(source.ast)
            .map(|stub| stub.name.clone());
        (source.file.library(self.db), name)
    }

    fn describe(&self, source: UnitSource) -> String {
        file_units(self.db, source.file)
            .get(source.ast)
            .map(|stub| format!("{}.{}", source.file.library(self.db), stub.name))
            .unwrap_or_default()
    }
}

fn article(kind: UnitKind) -> &'static str {
    match kind {
        UnitKind::Entity | UnitKind::Architecture => "an",
        _ => "a",
    }
}

impl Resolver<'_> {
    /// A unit named without a library: units made visible by use clauses,
    /// then the libraries of `use library.all`, then the current library.
    fn simple(&mut self, name: &Name, expect: Expect, loc: Loc) -> Option<(UnitId, UnitSource)> {
        if let Some(found) = self.use_visible(name, expect, loc).ok()? {
            return Some(found);
        }
        let work = self.work.clone();
        self.resolve(&work, expect, name, None, loc)
    }

    /// The unit a target or reference names, by an optional library prefix.
    fn named(
        &mut self,
        path: &[Name],
        expect: Expect,
        at: impl Fn(u32) -> Loc,
    ) -> Option<(Name, UnitId, UnitSource)> {
        match path {
            [name] => {
                let (id, source) = self.simple(name, expect, at(0))?;
                Some((id.library.clone(), id, source))
            }
            [lib, name] => {
                let lib = self.library(lib, at(0))?;
                let (id, source) = self.resolve(&lib, expect, name, None, at(1))?;
                Some((lib, id, source))
            }
            _ => None,
        }
    }
}

/// The libraries declared external, except bundled ones: a bundled library
/// is complete, so a unit missing from it is a missing unit.
fn external_libraries(db: &dyn Db, project: Project) -> Vec<Name> {
    let options = project.options(db);
    let bundled =
        |l: &Name| options.std == StdLibraries::Bundled && matches!(l.as_str(), "std" | "ieee");
    options
        .external_libraries
        .into_iter()
        .filter(|l| !bundled(l))
        .collect()
}

/// Resolve the context clause of a design unit, or the items of a context
/// declaration, and collect the unit's direct dependencies: its primary unit,
/// the entity a configuration configures and the architecture it selects, the
/// uninstantiated package of an instantiation, and entity aspects and direct
/// instantiations. Members named by use clauses are not checked here.
#[salsa::tracked(returns(clone))]
pub fn context_of(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<Context> {
    db.note_execution("context_of");
    let Some(stub) = file_units(db, unit.file).get(unit.ast).cloned() else {
        return Arc::default();
    };
    let library = unit.file.library(db);
    let mut r = Resolver {
        db,
        project,
        root: unit,
        work: library.clone(),
        external: external_libraries(db, project),
        // STD is implicitly visible in every design unit except a context
        // declaration (LRM 13.2).
        libraries: if stub.kind == UnitKind::Context {
            BTreeSet::new()
        } else {
            BTreeSet::from([Name::new("std")])
        },
        used: Vec::new(),
        used_all: Vec::new(),
        before_clause: None,
        selected_members: false,
        current: unit,
        deps: Vec::new(),
        issues: Vec::new(),
        stack: Vec::new(),
        expanded: Vec::new(),
        report: true,
        in_context_declaration: stub.kind == UnitKind::Context,
        cycle_site: None,
    };
    if stub.kind == UnitKind::Context {
        r.stack.push(unit);
    }
    if stub.preceded {
        r.issue(
            code::CONTEXT_BEFORE_CONTEXT,
            Loc::Preceding,
            format!(
                "the context clause before context declaration {} must be empty (LRM 13.1)",
                stub.name
            ),
        );
    }
    // A secondary unit sees the context of its primary unit first.
    let primary = match (stub.kind, &stub.target) {
        (UnitKind::Architecture, Some(t)) => {
            let own = t
                .library
                .as_ref()
                .is_none_or(|l| l.as_str() == "work" || *l == library);
            let seg = u32::from(t.library.is_some());
            own.then(|| r.resolve(&library, Expect::Entity, &t.name, None, Loc::Target { seg }))
                .flatten()
        }
        (UnitKind::PackageBody, _) => {
            r.resolve(&library, Expect::Package, &stub.name, None, Loc::UnitName)
        }
        _ => None,
    };
    if let Some((_, source)) = primary
        && let Some(primary_stub) = file_units(db, source.file).get(source.ast).cloned()
    {
        r.report = false;
        r.apply_items(source, &primary_stub);
        r.report = true;
    }
    r.apply_items(unit, &stub);
    r.in_context_declaration = false;
    let target_path =
        |t: &super::Target| -> Vec<Name> { t.library.iter().chain([&t.name]).cloned().collect() };
    let target_loc = |seg: u32| Loc::Target { seg };
    let mut target = None;
    match (stub.kind, &stub.target) {
        (UnitKind::Configuration, Some(t)) => {
            let path = target_path(t);
            if let Some((lib, id, entity)) = r.named(&path, Expect::Entity, target_loc) {
                target = Some(id.clone());
                let arch = stub.config_arch.as_ref().and_then(|arch| {
                    r.resolve(
                        &lib,
                        Expect::Architecture,
                        &id.primary,
                        Some(arch),
                        Loc::ConfigArch,
                    )
                });
                // Binding indications inside the block configuration see the
                // context of the configured entity and architecture.
                let saved = (
                    std::mem::replace(&mut r.work, lib),
                    std::mem::replace(&mut r.report, false),
                );
                for source in std::iter::once(entity).chain(arch.map(|(_, s)| s)) {
                    if let Some(s) = file_units(db, source.file).get(source.ast).cloned() {
                        r.apply_items(source, &s);
                    }
                }
                (r.work, r.report) = saved;
            }
        }
        (UnitKind::PackageInstance, Some(t)) => {
            let path = target_path(t);
            target = r
                .named(&path, Expect::Package, target_loc)
                .map(|(_, id, _)| id);
        }
        _ => {}
    }
    let mut binds: Vec<(UnitId, bool)> = Vec::new();
    for (index, reference) in stub.refs.iter().enumerate() {
        let Some(reference) = reference else { continue };
        let index = index as u32;
        let expect = if reference.configuration {
            Expect::Configuration
        } else {
            Expect::Entity
        };
        let at = |seg| Loc::Ref { index, seg };
        if let (Some((lib, id, _)), Some(arch)) = (
            r.named(&reference.path, expect, at),
            &reference.architecture,
        ) {
            let bound = UnitId {
                library: lib.clone(),
                kind: UnitKind::Architecture,
                primary: id.primary.clone(),
                secondary: Some(arch.clone()),
            };
            let found = !matches!(
                r.lookup(&lib, Expect::Architecture, &id.primary, Some(arch)),
                UnitLookup::Missing
            );
            if !binds.iter().any(|(b, _)| *b == bound) {
                binds.push((bound, found));
            }
        }
    }
    let std = Name::new("std");
    let standard = Name::new("standard");
    let is_standard = library == std
        && matches!(stub.kind, UnitKind::Package | UnitKind::PackageBody)
        && stub.name == standard;
    let (mut implicit, mut standard_missing, mut standard_kind) = (None, false, None);
    if stub.kind != UnitKind::Context && !is_standard {
        match r.lookup(&std, Expect::Package, &standard, None) {
            UnitLookup::Found(id, source) => {
                implicit = Some(Dep::Unit(
                    id,
                    source,
                    Site {
                        unit,
                        loc: Loc::UnitName,
                    },
                ));
            }
            UnitLookup::Missing if r.external.contains(&std) => {
                implicit = Some(Dep::External(std, standard));
            }
            UnitLookup::Missing => standard_missing = true,
            UnitLookup::WrongKind(kind) => standard_kind = Some(kind),
            // Duplicates are diagnosed where they are declared.
            UnitLookup::Ambiguous(_) => {}
        }
    }
    let mut libraries = r.libraries;
    libraries.insert(Name::new("work"));
    Arc::new(Context {
        libraries,
        deps: r.deps,
        target,
        binds,
        implicit,
        standard_missing,
        standard_kind,
        issues: r.issues,
    })
}
