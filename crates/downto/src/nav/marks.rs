//! The name occurrences of a design unit and what each denotes.
use crate::base::{FastMap, FastSet, Name, Span};
use crate::db::{Db, Project, SourceFile, parse};
use crate::hir::{
    self, Actual, Choice, DeclId, DeclKind, EntryKind, Expr, ExprId, ItemTree, Owner, RegionId,
    SourceMap, Src,
};
use crate::index::{self, AstPtr, FileAstId, UnitSource};
use crate::infer::{Fact, Inferred, Via};
use crate::resolve::{self, Arena, DeclKey, Def, Defer, Res, Site};
use crate::syntax::{SyntaxKind as K, SyntaxNode, SyntaxToken};
use crate::ty::{self, Overload, Ty, TypeKind};
use std::ops::Range;
use std::sync::Arc;

/// What a name occurrence denotes, free of byte offsets.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Target {
    /// A declaration, design unit or library, as name resolution
    /// identifies it.
    Def(Def),
    /// A predefined operation: the `n`th implicit operation of a type
    /// (LRM 5.1).
    Implicit(Ty, u32),
}

impl Target {
    /// The target with every declaration taken outside any instance: a
    /// member of an instance of a generic package or subprogram is
    /// navigated to, and referenced as, its declaration in the
    /// uninstantiated unit, which is where its defining name is written.
    pub fn plain(self) -> Self {
        fn key(mut k: DeclKey) -> DeclKey {
            k.instance = None;
            k
        }
        fn ty(t: Ty) -> Ty {
            match t {
                Ty::Decl(k) => Ty::Decl(key(k)),
                t => t,
            }
        }
        match self {
            Self::Def(Def::Decl(k)) => Self::Def(Def::Decl(key(k))),
            Self::Def(Def::Implicit(k)) => Self::Def(Def::Implicit(key(k))),
            Self::Def(Def::Alternative(k, n)) => Self::Def(Def::Alternative(key(k), n)),
            Self::Implicit(t, n) => Self::Implicit(ty(t), n),
            t => t,
        }
    }
}

/// One occurrence of a name in a file: its byte range and what it
/// denotes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Occurrence {
    pub range: Range<usize>,
    /// The declarations it denotes, in the order resolution lists them:
    /// one, or every candidate of an overloaded name that typing did not
    /// narrow. Never empty.
    pub targets: Vec<Target>,
    /// Whether this is the defining name of its target.
    pub declaration: bool,
}

/// The occurrences of a design unit or a file, sorted by range.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Marks {
    pub occurrences: Vec<Occurrence>,
    /// The length of the longest range, which bounds how far back a lookup
    /// looks.
    longest: usize,
}

impl Marks {
    fn new(mut occurrences: Vec<Occurrence>) -> Self {
        occurrences.sort_by(|a, b| {
            (a.range.start, a.range.end, !a.declaration).cmp(&(
                b.range.start,
                b.range.end,
                !b.declaration,
            ))
        });
        occurrences.dedup_by(|b, a| a.range == b.range && a.targets == b.targets);
        let longest = occurrences.iter().map(|o| o.range.len()).max().unwrap_or(0);
        Self {
            occurrences,
            longest,
        }
    }

    /// The innermost occurrence whose range covers byte `at`, the shortest
    /// one where ranges nest. A binary search and a scan back over the
    /// occurrences that start within the longest range of `at`.
    pub fn at(&self, at: usize) -> Option<&Occurrence> {
        let end = self.occurrences.partition_point(|o| o.range.start <= at);
        self.occurrences[..end]
            .iter()
            .rev()
            .take_while(|o| o.range.start + self.longest > at)
            .filter(|o| at < o.range.end)
            .min_by_key(|o| o.range.len())
    }
}

/// The occurrences of the design unit `unit` and its bodies.
pub fn unit_marks(db: &dyn Db, project: Project, unit: UnitSource) -> Arc<Marks> {
    unit_marks_query(db, project, unit.file, unit.ast)
}

#[salsa::tracked(returns(clone))]
pub fn unit_marks_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<Marks> {
    db.note_execution("unit marks");
    let unit = UnitSource { file, ast };
    let mut out = Collect {
        db,
        project,
        file,
        nodes: resolve::Nodes::default(),
        occurrences: Vec::new(),
        bound: bound_instances(db, unit),
    };
    out.unit_name(unit);
    for arena in crate::infer::arenas(db, unit) {
        out.arena(arena);
    }
    out.alternatives(unit);
    out.closing_names(unit);
    out.unbind();
    Arc::new(Marks::new(out.occurrences))
}

/// The occurrences of every design unit of `file`, sorted by range.
pub fn file_marks(db: &dyn Db, project: Project, file: SourceFile) -> Arc<Marks> {
    file_marks_query(db, project, file)
}

#[salsa::tracked(returns(clone))]
pub fn file_marks_query(db: &dyn Db, project: Project, file: SourceFile) -> Arc<Marks> {
    db.note_execution("file marks");
    let mut occurrences = Vec::new();
    for s in index::file_units(db, file).units().iter() {
        let marks = unit_marks(db, project, UnitSource { file, ast: s.ast });
        occurrences.extend(marks.occurrences.iter().cloned());
    }
    Arc::new(Marks::new(occurrences))
}

/// An overload typing chose for an expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypingChoice {
    /// The byte range of the expression.
    pub range: Range<usize>,
    /// What typing chose: members of instances keyed in their instance.
    pub target: Target,
    /// The expression is in the pathname of an external name, which
    /// `downto exprs` does not print.
    pub external: bool,
}

/// The overload typing chose for each expression of `file` that it
/// resolved to one, as `downto exprs` prints it after `via`. For checking
/// navigation against typing.
pub fn typing_choices(db: &dyn Db, project: Project, file: SourceFile) -> Vec<TypingChoice> {
    let mut out = Vec::new();
    for s in index::file_units(db, file).units().iter() {
        let unit = UnitSource { file, ast: s.ast };
        for arena in crate::infer::arenas(db, unit) {
            let typing = crate::infer::infer_arena(db, project, arena);
            let (_, map) = exprs_of(db, arena);
            let facts = typing
                .facts
                .iter()
                .enumerate()
                .map(|(i, f)| (ExprId(i as u32), f, false));
            let external = typing.external_facts.iter().map(|(e, f)| (*e, f, true));
            for (e, f, external) in facts.chain(external) {
                if let Fact::Typed(t) = f
                    && let Via::Overload(o) = &t.via
                    && let Some((start, end, _)) = map.expr_node(e)
                {
                    out.push(TypingChoice {
                        range: start..end,
                        target: overload_target(o),
                        external,
                    });
                }
            }
        }
    }
    out
}

/// The defining name of a target in the current text, when it has one: a
/// declaration other than an implicit one, or a design unit.
pub fn target_span(db: &dyn Db, target: &Target) -> Option<Span> {
    match target {
        Target::Def(Def::Decl(k)) => resolve::decl_span(db, k),
        Target::Def(Def::Alternative(k, label)) => {
            let span = resolve::decl_span(db, k)?;
            let unit = k.arena.unit();
            let root = ast_node(db, unit, unit.ast)?;
            let name = root
                .descendants()
                .find(|n| n.kind() == K::DefiningName && n.text_range() == span.range)?;
            let statement = name.parent()?.parent()?;
            let range = statement.children().find_map(|a| {
                let defining = alternative_label(&a)?;
                let token = defining.significant_tokens().find(|t| !t.is_missing())?;
                (Name::new(token.text()) == *label).then(|| token.text_range())
            })?;
            Some(Span {
                source: span.source,
                range,
            })
        }
        Target::Def(Def::Unit(u)) => {
            let node = ast_node(db, *u, u.ast)?;
            let name = crate::syntax::ast::LibraryUnit::cast(node)?.name()?;
            Some(Span {
                source: u.file.id(db),
                range: name.text_range(),
            })
        }
        _ => None,
    }
}

/// The component instances of a unit that a configuration specification
/// may bind: one in the declarative part immediately enclosing the instance
/// that lists its label, or `others` or `all` (LRM 7.3.1). Each as the range
/// of the instance's component name and that of the specification's; the
/// specification binds the instance when both denote the same component
/// declaration.
fn bound_instances(db: &dyn Db, unit: UnitSource) -> Vec<(Range<usize>, Range<usize>)> {
    let mut out = Vec::new();
    let Some(root) = ast_node(db, unit, unit.ast) else {
        return out;
    };
    let identifiers = |n: &SyntaxNode| -> Vec<SyntaxToken> {
        n.significant_tokens()
            .filter(|t| {
                !t.is_missing()
                    && matches!(
                        t.kind(),
                        crate::Kind::Identifier | crate::Kind::ExtendedIdentifier
                    )
            })
            .collect()
    };
    for spec in root
        .descendants()
        .filter(|n| n.kind() == K::ComponentSpecification)
    {
        let Some(component) = identifiers(&spec).last().map(|t| t.text_range()) else {
            continue;
        };
        let list = spec.children().find(|c| c.kind() == K::InstantiationList);
        let every = list.as_ref().is_some_and(|l| {
            l.significant_tokens()
                .any(|t| matches!(t.kind(), crate::Kind::Others | crate::Kind::All))
        });
        let labels: FastSet<Name> = list
            .iter()
            .flat_map(&identifiers)
            .map(|t| Name::new(t.text()))
            .collect();
        // The configuration specification, its declarative part and the
        // region whose statements it configures.
        let Some(region) = spec
            .parent()
            .and_then(|s| s.parent())
            .and_then(|d| d.parent())
        else {
            continue;
        };
        let statements = region
            .children()
            .filter(|c| c.kind() == K::ConcurrentStatements)
            .flat_map(|s| s.children().collect::<Vec<_>>());
        for statement in statements {
            let name = match statement.kind() {
                K::AmbiguousInstantiationOrCall => statement
                    .children()
                    .find(|c| matches!(c.kind(), K::SimpleName | K::SelectedName)),
                K::ComponentInstantiation => statement
                    .children()
                    .find(|c| c.kind() == K::InstantiatedUnit)
                    .filter(|u| {
                        !u.significant_tokens().any(|t| {
                            matches!(t.kind(), crate::Kind::Entity | crate::Kind::Configuration)
                        })
                    })
                    .and_then(|u| {
                        u.children()
                            .find(|c| matches!(c.kind(), K::SimpleName | K::SelectedName))
                    }),
                _ => None,
            };
            let Some(last) = name.as_ref().and_then(|n| identifiers(n).pop()) else {
                continue;
            };
            let label = statement
                .children()
                .find(|c| c.kind() == K::Label)
                .and_then(|l| identifiers(&l).first().map(|t| Name::new(t.text())));
            if every || label.is_some_and(|l| labels.contains(&l)) {
                out.push((last.text_range(), component.clone()));
            }
        }
    }
    out
}

fn ast_node(db: &dyn Db, unit: UnitSource, ast: FileAstId) -> Option<SyntaxNode> {
    let tree = &parse(db, unit.file).tree;
    index::ast_id_map(db, unit.file).ptr(ast)?.to_node(tree)
}

/// The tree of declarations of an arena.
enum Tree {
    Unit(Arc<ItemTree>),
    Body(Arc<hir::Body>),
}

impl Tree {
    fn of(db: &dyn Db, arena: Arena) -> Self {
        match arena {
            Arena::Unit(u) => Self::Unit(hir::item_tree(db, u)),
            Arena::Body(b) => Self::Body(hir::body(db, b)),
        }
    }
    fn get(&self) -> &ItemTree {
        match self {
            Self::Unit(t) => t,
            Self::Body(b) => &b.locals,
        }
    }
}

/// The expressions of an arena and their syntax.
fn exprs_of(db: &dyn Db, arena: Arena) -> (Arc<[Expr]>, Arc<SourceMap>) {
    match arena {
        Arena::Unit(u) => {
            let (exprs, map) = hir::decl_exprs_with_source_map(db, u);
            (exprs.exprs.as_slice().into(), map)
        }
        Arena::Body(b) => {
            let (body, map) = hir::body_with_source_map(db, b);
            (body.exprs.as_slice().into(), map)
        }
    }
}

/// The record element declaration `name` of the record type `record`.
fn field(db: &dyn Db, record: &DeclKey, name: &Name) -> Option<DeclKey> {
    member(db, record, |d| {
        d.kind == DeclKind::Field && d.name.as_ref() == Some(name)
    })
}

/// The declaration of the region that `owner` opens that `pick` accepts,
/// through the interface lists of the region too, keyed in the instance of
/// `owner`.
fn member(db: &dyn Db, owner: &DeclKey, pick: impl Fn(&hir::Decl) -> bool) -> Option<DeclKey> {
    let (file, ast, key) = crate::infer::split(owner.arena);
    let table = resolve::table_query(db, file, ast, key);
    let tree = Tree::of(db, owner.arena);
    let tree = tree.get();
    let region = tree.decl(table.find(owner)?).region?;
    let mut regions = vec![region];
    while let Some(r) = regions.pop() {
        for entry in &tree.region(r).entries {
            match entry.kind {
                EntryKind::Decl(d) if pick(tree.decl(d)) => {
                    let mut k = table.key(d)?.clone();
                    k.instance = owner.instance.clone();
                    return Some(k);
                }
                EntryKind::Interface(i) => regions.push(i),
                _ => {}
            }
        }
    }
    None
}

/// The links between the expressions of an arena that navigation follows:
/// the call whose name each expression is, the call whose formal it is,
/// and the aggregate whose choice it is.
#[derive(Default)]
struct Links {
    call_of_name: FastMap<ExprId, ExprId>,
    call_of_formal: FastMap<ExprId, ExprId>,
    aggregate_of_choice: FastMap<ExprId, ExprId>,
    /// The declaration typing found for each simple name as a choice of an
    /// array aggregate.
    choices: FastMap<ExprId, DeclKey>,
}

impl Links {
    fn new(exprs: &[Expr], typing: &Inferred) -> Self {
        let mut l = Links {
            choices: typing.choices.iter().cloned().collect(),
            ..Links::default()
        };
        for (i, e) in exprs.iter().enumerate() {
            let id = ExprId(i as u32);
            match e {
                Expr::Apply { prefix, args } => {
                    l.call_of_name.insert(*prefix, id);
                    for a in args {
                        if let Some(f) = a.formal
                            && !matches!(a.actual, Actual::Box)
                        {
                            l.call_of_formal.insert(f, id);
                        }
                    }
                }
                Expr::Aggregate(list) => {
                    for a in list {
                        for c in a.choices.iter().flatten() {
                            if let Choice::Expr(c) = c {
                                l.aggregate_of_choice.insert(*c, id);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        l
    }
}

struct Collect<'a> {
    db: &'a dyn Db,
    project: Project,
    file: SourceFile,
    nodes: resolve::Nodes,
    occurrences: Vec<Occurrence>,
    /// The component names of the instances a configuration specification
    /// may bind, each with the component name of the specification.
    bound: Vec<(Range<usize>, Range<usize>)>,
}

impl Collect<'_> {
    fn push(&mut self, range: Range<usize>, targets: Vec<Target>, declaration: bool) {
        let mut targets: Vec<Target> = targets.into_iter().map(Target::plain).collect();
        let mut seen = crate::base::FastSet::default();
        targets.retain(|t| seen.insert(t.clone()));
        if !targets.is_empty() && !range.is_empty() {
            self.occurrences.push(Occurrence {
                range,
                targets,
                declaration,
            });
        }
    }

    /// The label of each alternative of a generate statement is a defining
    /// name of the alternative of that statement (LRM 11.8).
    fn alternatives(&mut self, unit: UnitSource) {
        let Some(root) = ast_node(self.db, unit, unit.ast) else {
            return;
        };
        let at: FastMap<(usize, usize), usize> = self
            .occurrences
            .iter()
            .enumerate()
            .map(|(i, o)| ((o.range.start, o.range.end), i))
            .collect();
        let mut found = Vec::new();
        for alternative in root
            .descendants()
            .filter(|n| matches!(n.kind(), K::CaseGenerateAlternative | K::IfGenerateBranch))
        {
            let Some(token) = alternative_label(&alternative)
                .and_then(|d| d.significant_tokens().find(|t| !t.is_missing()))
            else {
                continue;
            };
            let Some(statement) = alternative.parent().as_ref().and_then(designator) else {
                continue;
            };
            let range = statement.text_range();
            let Some(&i) = at.get(&(range.start, range.end)) else {
                continue;
            };
            if let Some(Target::Def(Def::Decl(k))) = self.occurrences[i].targets.first() {
                let target = Target::Def(Def::Alternative(k.clone(), Name::new(token.text())));
                found.push((token.text_range(), target));
            }
        }
        for (range, target) in found {
            self.push(range, vec![target], true);
        }
    }

    /// A closing name repeats the designator or label of the construct it
    /// ends (LRM 3, 4, 5, 10, 11): it denotes what that defining name
    /// denotes. A closing name that spells another name is an error
    /// (DT0102) and no occurrence.
    fn closing_names(&mut self, unit: UnitSource) {
        let Some(root) = ast_node(self.db, unit, unit.ast) else {
            return;
        };
        let at: FastMap<(usize, usize), usize> = self
            .occurrences
            .iter()
            .enumerate()
            .map(|(i, o)| ((o.range.start, o.range.end), i))
            .collect();
        let mut found = Vec::new();
        for closing in root.descendants().filter(|n| n.kind() == K::ClosingName) {
            let Some(token) = closing.significant_tokens().find(|t| !t.is_missing()) else {
                continue;
            };
            // The construct is the node that holds `end`, or the
            // declaration or alternative around a type definition or a
            // generate statement body.
            let owner = closing.parent();
            let outer = owner.as_ref().and_then(|o| o.parent());
            let Some(designator) = [owner, outer]
                .into_iter()
                .flatten()
                .find_map(|n| designator(&n))
            else {
                continue;
            };
            let Some(name) = designator.significant_tokens().find(|t| !t.is_missing()) else {
                continue;
            };
            if Name::new(name.text()) != Name::new(token.text()) {
                continue;
            }
            let range = name.text_range();
            if let Some(&i) = at.get(&(range.start, range.end)) {
                found.push((token.text_range(), self.occurrences[i].targets.clone()));
            }
        }
        for (range, targets) in found {
            self.push(range, targets, false);
        }
    }

    /// An instance that a configuration specification binds has no default
    /// binding (LRM 7.3.1, 7.3.3): its component name keeps the component
    /// alone where the specification names the same component declaration,
    /// either through an alias or not (LRM 6.6.1).
    fn unbind(&mut self) {
        let at: FastMap<(usize, usize), usize> = self
            .occurrences
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.declaration)
            .map(|(i, o)| ((o.range.start, o.range.end), i))
            .collect();
        for (instance, spec) in std::mem::take(&mut self.bound) {
            let (Some(&i), Some(&s)) = (
                at.get(&(instance.start, instance.end)),
                at.get(&(spec.start, spec.end)),
            ) else {
                continue;
            };
            if self.occurrences[i].targets.len() < 2 {
                continue;
            }
            let component = |o: &Occurrence| match o.targets.first()? {
                Target::Def(d) => resolve::component_of(self.db, self.project, d),
                _ => None,
            };
            let of_instance = component(&self.occurrences[i]);
            if of_instance.is_some() && of_instance == component(&self.occurrences[s]) {
                self.occurrences[i].targets.truncate(1);
            }
        }
    }

    /// The name of a design unit is the defining name of the unit; the name
    /// of a package body names the package it completes.
    fn unit_name(&mut self, unit: UnitSource) {
        let own = Target::Def(Def::Unit(unit));
        let package = match resolve::unit_id(self.db, unit) {
            Some(id) if id.kind == index::UnitKind::PackageBody => {
                resolve::extended_unit(self.db, self.project, unit, index::UnitKind::PackageBody)
            }
            _ => None,
        };
        if let Some(span) = target_span(self.db, &own) {
            match package {
                Some(p) => self.push(span.range, vec![Target::Def(Def::Unit(p))], false),
                None => self.push(span.range, vec![own], true),
            }
        }
    }

    fn arena(&mut self, arena: Arena) {
        let db = self.db;
        let resolved = ty::narrowed(db, self.project, arena);
        let typing = crate::infer::infer_arena(db, self.project, arena);
        let (exprs, map) = exprs_of(db, arena);
        let links = Links::new(&exprs, &typing);
        // A name that resolution takes to a body completing a declaration
        // denotes that declaration, as the body's own name does.
        let completes: FastMap<&DeclKey, &DeclKey> =
            resolved.specs.iter().map(|(b, s)| (b, s)).collect();
        let declared = |t: Target| match t {
            Target::Def(Def::Decl(k)) => match completes.get(&k) {
                Some(s) => Target::Def(Def::Decl((*s).clone())),
                None => Target::Def(Def::Decl(k)),
            },
            t => t,
        };
        let names = defining_names(db, &self.nodes, arena);
        // The alias declaration whose name with a signature each expression
        // is: the signature selects one subprogram or literal (LRM 6.6.3).
        let aliased: FastMap<ExprId, DeclKey> = {
            let data: Vec<hir::DeclData> = match arena {
                Arena::Unit(u) => hir::decl_exprs(db, u).decls.clone(),
                Arena::Body(b) => hir::body(db, b).decl_data.clone(),
            };
            names
                .iter()
                .filter_map(|(id, k, _)| match data.get(id.0 as usize) {
                    Some(hir::DeclData::Alias {
                        target,
                        signature: Some(_),
                        ..
                    }) => Some((*target, k.clone())),
                    _ => None,
                })
                .collect()
        };
        // The component names of the arena's component instantiations.
        let instances: FastSet<ExprId> = match arena {
            Arena::Body(b) => hir::body(db, b)
                .stmts
                .iter()
                .filter_map(|s| match &s.kind {
                    hir::StmtKind::Instance {
                        unit: hir::InstantiatedUnit::Component { name, .. },
                        ..
                    } => Some(*name),
                    hir::StmtKind::InstanceOrCall(e) => Some(*e),
                    _ => None,
                })
                .collect(),
            Arena::Unit(_) => FastSet::default(),
        };
        for u in &resolved.uses {
            let targets = match &u.res {
                // The predefined operations of a type: typing chose one. Those
                // of a generic type seen through an instance are the
                // operations of its actual (LRM 6.5.3), which typing names.
                Res::Def(d @ Def::Implicit(_)) => match &u.site {
                    Site::Expr(a, e) if *a == arena => vec![
                        self.chosen(&typing, &links, *e)
                            .and_then(|t| self.among(t, std::slice::from_ref(d)))
                            .unwrap_or_else(|| Target::Def(d.clone())),
                    ],
                    _ => vec![Target::Def(d.clone())],
                },
                Res::Def(d) => {
                    let mut v = vec![Target::Def(d.clone())];
                    // An instance of a component names, beside the
                    // component, the entity of its default binding (LRM
                    // 7.3.3), unless a configuration specification binds
                    // it: see `unbind`.
                    if let (Site::Expr(a, e), Some(at)) = (&u.site, u.at)
                        && *a == arena
                        && instances.contains(e)
                        && let Some(k) = resolve::component_of(db, self.project, d)
                        && let Some(entity) =
                            resolve::default_entity(db, self.project, &[at], false, &k)
                    {
                        v.push(Target::Def(Def::Unit(entity)));
                    }
                    v
                }
                Res::Formal(Some(d)) => vec![Target::Def(d.clone())],
                Res::Overloaded(ds) => match &u.site {
                    Site::Expr(a, e) if *a == arena => {
                        match self
                            .chosen(&typing, &links, *e)
                            .or_else(|| self.signature_target(aliased.get(e)?))
                            .and_then(|t| self.among(t, ds))
                        {
                            Some(t) => vec![t],
                            None => ds.iter().map(|d| Target::Def(d.clone())).collect(),
                        }
                    }
                    _ => ds.iter().map(|d| Target::Def(d.clone())).collect(),
                },
                Res::Deferred(Defer::Field) => match &u.site {
                    Site::Expr(a, e) if *a == arena => self
                        .element(&typing, &exprs, *e)
                        .or_else(|| self.chosen(&typing, &links, *e))
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                },
                Res::Deferred(Defer::Choice) => match &u.site {
                    Site::Expr(a, e) if *a == arena => self
                        .choice(&typing, &links, &u.name, *e)
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                },
                Res::Formal(None) => match &u.site {
                    Site::Expr(a, e) if *a == arena => self
                        .formal(&typing, &links, &u.name, *e)
                        .into_iter()
                        .collect(),
                    _ => Vec::new(),
                },
                Res::Deferred(Defer::External) | Res::PredefinedAttribute | Res::Unresolved => {
                    Vec::new()
                }
            };
            if targets.is_empty() {
                continue;
            }
            let Some(span) = resolve::locate(db, &self.nodes, &u.site) else {
                continue;
            };
            if span.source == self.file.id(db) {
                let targets = targets.into_iter().map(&declared).collect();
                self.push(span.range, targets, false);
            }
        }
        self.operators(arena, &exprs, &map, &typing);
        self.definitions(&names, &resolved.specs);
    }

    /// The subprogram, operator or enumeration literal typing chose for the
    /// overloaded name `e`, as the name of a call or alone.
    fn chosen(&self, typing: &Inferred, links: &Links, e: ExprId) -> Option<Target> {
        let via = |x: ExprId| match typing.fact(x) {
            Some(Fact::Typed(t)) => match &t.via {
                Via::Overload(o) => Some(overload_target(o)),
                _ => None,
            },
            _ => None,
        };
        via(e).or_else(|| via(*links.call_of_name.get(&e)?))
    }

    /// What the signature of the alias declaration `alias` selects.
    fn signature_target(&self, alias: &DeclKey) -> Option<Target> {
        match ty::decl_type(self.db, self.project, alias) {
            ty::DeclTy::Alias(ty::AliasTy::Subprogram { target, .. }) => {
                Some(overload_target(&target))
            }
            _ => None,
        }
    }

    /// The candidate of name resolution that denotes `chosen`: the chosen
    /// declaration itself, the predefined operation of a type among the
    /// candidates, or an alias among them whose target typing went
    /// through. `None` when no candidate denotes it, so that the occurrence
    /// keeps every candidate rather than naming one the name does not.
    fn among(&self, chosen: Target, ds: &[Def]) -> Option<Target> {
        let chosen = chosen.plain();
        let plain = |d: &Def| Target::Def(d.clone()).plain();
        if ds.iter().any(|d| plain(d) == chosen) {
            return Some(chosen);
        }
        if let Target::Implicit(ty, _) = &chosen {
            let of = |d: &Def| match (ty, d) {
                (Ty::Decl(_), Def::Implicit(k)) => {
                    ty::implicit_type(self.db, self.project, &k.uninstantiated()) == *ty
                }
                (Ty::Decl(_), _) => false,
                _ => ty::with_universal(self.db, d),
            };
            if ds.iter().any(of) {
                return Some(chosen);
            }
            // The operations of a type seen through an instance are those of
            // its actual (LRM 6.5.3), which typing names.
            if ds
                .iter()
                .any(|d| matches!(d, Def::Implicit(k) if k.instance.is_some()))
            {
                return Some(chosen);
            }
        }
        let target = match &chosen {
            Target::Def(Def::Decl(k)) => Overload::Decl(k.clone()),
            Target::Implicit(ty, n) => Overload::Implicit(ty.clone(), *n),
            _ => return None,
        };
        ds.iter().find_map(|d| {
            let Def::Decl(k) = d else { return None };
            match ty::decl_type(self.db, self.project, k) {
                ty::DeclTy::Alias(ty::AliasTy::Subprogram { target: t, .. })
                    if overload_target(&t).plain() == overload_target(&target).plain() =>
                {
                    Some(Target::Def(d.clone()))
                }
                _ => None,
            }
        })
    }

    /// The record element that the selected name `e` denotes, as typing
    /// found it among the elements of the type of its prefix (LRM 8.3).
    fn element(&self, typing: &Inferred, exprs: &[Expr], e: ExprId) -> Option<Target> {
        let Some(Expr::Selected { prefix, .. }) = exprs.get(e.0 as usize) else {
            return None;
        };
        let Some(Fact::Typed(t)) = typing.fact(e) else {
            return None;
        };
        let Via::Element(name) = &t.via else {
            return None;
        };
        let Some(Fact::Typed(p)) = typing.fact(*prefix) else {
            return None;
        };
        let record = self.record_of(&p.ty)?;
        field(self.db, &record, name).map(|k| Target::Def(Def::Decl(k)))
    }

    /// The record type of a value of type `ty`, or of the object a value of
    /// an access type `ty` designates (LRM 8.3).
    fn record_of(&self, ty: &Ty) -> Option<DeclKey> {
        let Ty::Decl(k) = ty else { return None };
        match ty::decl_type(self.db, self.project, k) {
            ty::DeclTy::Type(td) => match td.kind {
                TypeKind::Record { .. } => Some(k.clone()),
                TypeKind::Access { designated } => match designated.base {
                    Ty::Decl(d) => match ty::decl_type(self.db, self.project, &d) {
                        ty::DeclTy::Type(td) if matches!(td.kind, TypeKind::Record { .. }) => {
                            Some(d)
                        }
                        _ => None,
                    },
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        }
    }

    /// The declaration a simple name as a choice of an aggregate denotes:
    /// for an array aggregate, as typing resolved it; for a record
    /// aggregate, the element of that name (LRM 9.3.3.2).
    fn choice(&self, typing: &Inferred, links: &Links, name: &Name, e: ExprId) -> Option<Target> {
        if let Some(k) = links.choices.get(&e) {
            return Some(Target::Def(Def::Decl(k.clone())));
        }
        if let Some(t) = self.chosen(typing, links, e) {
            return Some(t);
        }
        let aggregate = *links.aggregate_of_choice.get(&e)?;
        let Some(Fact::Typed(t)) = typing.fact(aggregate) else {
            return None;
        };
        let record = self.record_of(&t.ty)?;
        field(self.db, &record, name).map(|k| Target::Def(Def::Decl(k)))
    }

    /// The parameter that the formal designator `e` of a named association
    /// of a subprogram call names, in the subprogram typing chose for the
    /// call (LRM 6.5.7.1).
    fn formal(&self, typing: &Inferred, links: &Links, name: &Name, e: ExprId) -> Option<Target> {
        let call = *links.call_of_formal.get(&e)?;
        let Some(Fact::Typed(t)) = typing.fact(call) else {
            return None;
        };
        let Via::Overload(Overload::Decl(k)) = &t.via else {
            return None;
        };
        let p = member(self.db, k, |d| {
            matches!(d.kind, DeclKind::InterfaceObject { .. }) && d.name.as_ref() == Some(name)
        })?;
        Some(Target::Def(Def::Decl(p)))
    }

    /// The operator symbols of the arena's operations whose operator typing
    /// chose (LRM 9.2).
    fn operators(&mut self, arena: Arena, exprs: &[Expr], map: &SourceMap, typing: &Inferred) {
        let unit = arena.unit();
        let tree = &parse(self.db, unit.file).tree;
        for (i, e) in exprs.iter().enumerate() {
            if !matches!(e, Expr::Binary { .. } | Expr::Unary { .. }) {
                continue;
            }
            let id = ExprId(i as u32);
            let Some(Fact::Typed(t)) = typing.fact(id) else {
                continue;
            };
            let Via::Overload(o) = &t.via else {
                continue;
            };
            let Some((start, end, kind)) = map.expr_node(id) else {
                continue;
            };
            if !matches!(kind, K::BinaryExpr | K::PrefixExpr) {
                continue;
            }
            let Some(node) = (AstPtr {
                kind,
                range: start..end,
            })
            .to_node(tree) else {
                continue;
            };
            let Some(op) = node
                .child_tokens()
                .find(|t| !t.kind().is_trivia() && !t.is_missing())
            else {
                continue;
            };
            self.push(op.text_range(), vec![overload_target(o)], false);
        }
    }

    /// The defining name of each declaration of the arena. A subprogram
    /// body, protected type body or nested package body that completes a
    /// declaration names that declaration.
    fn definitions(
        &mut self,
        names: &[(DeclId, DeclKey, Range<usize>)],
        specs: &[(DeclKey, DeclKey)],
    ) {
        let completes: FastMap<&DeclKey, &DeclKey> = specs.iter().map(|(b, s)| (b, s)).collect();
        for (_, k, range) in names.iter().cloned() {
            match completes.get(&k) {
                Some(spec) => {
                    self.push(range, vec![Target::Def(Def::Decl((*spec).clone()))], false)
                }
                None => self.push(range, vec![Target::Def(Def::Decl(k))], true),
            }
        }
    }
}

/// The defining name of each declaration of an arena that declares
/// something, with its id and key: not a specification, a disconnection
/// or an implicit declaration. Labels of concurrent statements are found
/// by one walk of each region's syntax.
pub(super) fn defining_names(
    db: &dyn Db,
    nodes: &resolve::Nodes,
    arena: Arena,
) -> Vec<(DeclId, DeclKey, Range<usize>)> {
    let (file, ast, key) = crate::infer::split(arena);
    let table = resolve::table_query(db, file, ast, key);
    let tree = Tree::of(db, arena);
    let tree = tree.get();
    let mut out = Vec::new();
    let mut labels: FastMap<RegionId, FastMap<Name, Vec<Range<usize>>>> = FastMap::default();
    let mut nth: FastMap<(RegionId, Name), usize> = FastMap::default();
    for (i, d) in tree.decls.iter().enumerate() {
        if matches!(
            d.kind,
            DeclKind::AttributeSpec { .. }
                | DeclKind::Disconnection
                | DeclKind::ConfigurationSpec { .. }
        ) {
            continue;
        }
        let Some(name) = &d.name else { continue };
        let id = DeclId(i as u32);
        let Some(k) = table.key(id) else {
            continue;
        };
        let range = match d.src {
            Src::Implicit => continue,
            Src::Label => {
                let region = tree.region_of_decl(id);
                let found = labels
                    .entry(region)
                    .or_insert_with(|| labels_of(db, arena, tree, region));
                // Duplicated labels are told apart by their order.
                let seen = nth.entry((region, name.clone())).or_insert(0);
                *seen += 1;
                match found.get(name).and_then(|l| l.get(*seen - 1)) {
                    Some(r) => r.clone(),
                    None => continue,
                }
            }
            Src::Ast(_) | Src::Stmt(_) => {
                match resolve::locate(db, nodes, &Site::Decl(k.clone())) {
                    Some(span) if span.source == file.id(db) => span.range,
                    _ => continue,
                }
            }
        };
        out.push((id, k.clone(), range));
    }
    out
}

/// The label tokens of the concurrent statements directly within the
/// statement part of `region`, by label in order.
fn labels_of(
    db: &dyn Db,
    arena: Arena,
    tree: &ItemTree,
    region: RegionId,
) -> FastMap<Name, Vec<Range<usize>>> {
    let mut out: FastMap<Name, Vec<Range<usize>>> = FastMap::default();
    let unit = arena.unit();
    let ast = match &tree.region(region).owner {
        Owner::Unit(_) => Some(unit.ast),
        Owner::Decl(d) => match tree.decl(*d).src {
            Src::Ast(a) => Some(a),
            _ => None,
        },
        Owner::Process { ast }
        | Owner::Block { ast }
        | Owner::ForGenerate { ast }
        | Owner::Alternative { ast, .. }
        | Owner::BlockConfiguration { ast, .. }
        | Owner::ComponentConfiguration { ast, .. } => Some(*ast),
        Owner::Body | Owner::Interface(_) | Owner::Loop { .. } => None,
    };
    let Some(root) = ast.and_then(|a| ast_node(db, unit, a)) else {
        return out;
    };
    let mut stack: Vec<SyntaxNode> = root.children().collect();
    stack.reverse();
    while let Some(n) = stack.pop() {
        if let Some(label) = n.children().find(|c| c.kind() == K::Label)
            && let Some(t) = label_token(&label)
        {
            out.entry(Name::new(t.text()))
                .or_default()
                .push(t.text_range());
        }
        if matches!(
            n.kind(),
            K::ProcessStatement
                | K::BlockStatement
                | K::ForGenerate
                | K::IfGenerate
                | K::CaseGenerate
                | K::SubprogramBody
        ) {
            continue;
        }
        let mut children: Vec<SyntaxNode> = n.children().collect();
        children.reverse();
        stack.extend(children);
    }
    out
}

/// The first identifier of a label node.
fn label_token(label: &SyntaxNode) -> Option<SyntaxToken> {
    label.significant_tokens().find(|t| {
        !t.is_missing()
            && matches!(
                t.kind(),
                crate::Kind::Identifier | crate::Kind::ExtendedIdentifier
            )
    })
}

fn overload_target(o: &Overload) -> Target {
    match o {
        Overload::Decl(k) => Target::Def(Def::Decl(k.clone())),
        Overload::Implicit(t, i) => Target::Implicit(t.clone(), *i),
    }
}

/// The defining name of the designator or label a construct declares: a
/// defining name among its children, that of its label or that of its
/// subprogram specification. `None` for a construct that declares none.
fn designator(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.children().find_map(|c| match c.kind() {
        K::DefiningName => Some(c),
        K::Label | K::SubprogramSpecification => c.children().find(|d| d.kind() == K::DefiningName),
        _ => None,
    })
}

/// The defining name of the label of a generate statement's alternative.
fn alternative_label(node: &SyntaxNode) -> Option<SyntaxNode> {
    if !matches!(
        node.kind(),
        K::CaseGenerateAlternative | K::IfGenerateBranch
    ) {
        return None;
    }
    node.children()
        .find(|c| c.kind() == K::Label)?
        .children()
        .find(|d| d.kind() == K::DefiningName)
}
