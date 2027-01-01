//! Resolution of every name use of a unit's declarations and of each body.
use super::data::{Exprs, Held, Items, exprs, items, name_path, stub, unit_kind};
use super::imports::{
    TYPE_MARK, is_type_mark, region_imports, undenoted, uninstantiated_decl, uninstantiated_unit,
    wrong_kind,
};
use super::scope::{
    Frame, alternatives_of, chain, configured, extended_unit, label_decl, label_region,
};
use super::table::{ItemDef, Table, join, overloadable, table};
use super::through::seen_with;
use super::visible::{
    Denoted, FEW, Selected, Visible, alias_target, alike, base_declaration, component_of,
    container_of, decl_kind, decl_of, denoted_component, item_def, mark_bases, may_be_one,
    needs_signature, resolve_name, resolve_overloads, resolve_path, select, what,
};
use super::{Arena, Def, Defer, Issue, NameUse, Pos, Res, Resolved, ScopeId, Site, code};
use crate::base::{FastMap, FastSet, Name};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{
    self, Actual, Assoc, Binding, Body, BodyId, BodyKey, Choice, Constraint, DeclData, DeclId,
    DeclKind, Entities, EntityAspect, EntityClass, EntryKind, Expr, ExprId, Index, Instances,
    InstantiatedUnit, ItemTree, LabelClass, ListKind, Literal, Owner, RegionData, RegionId,
    Resolution, Scheme, Signals, Signature, Src, StmtId, StmtKind, SubtypeIndication, TypeDef,
    TypeKind, Values, Waveform, Waveforms,
};
use crate::index::{Expect, FileAstId, UnitKind, UnitLookup, UnitSource, context_of, lookup_unit};
use std::sync::Arc;

/// Attribute designators predefined by LRM 16.2.
pub(crate) const PREDEFINED_ATTRIBUTES: &[&str] = &[
    "active",
    "ascending",
    "base",
    "delayed",
    "driving",
    "driving_value",
    "element",
    "event",
    "high",
    "image",
    "instance_name",
    "last_active",
    "last_event",
    "last_value",
    "left",
    "leftof",
    "length",
    "low",
    "path_name",
    "pos",
    "pred",
    "quiet",
    "range",
    "reverse_range",
    "right",
    "rightof",
    "simple_name",
    "stable",
    "subtype",
    "succ",
    "transaction",
    "val",
    "value",
];

/// Whether an attribute of this designator, in lower case, is predefined.
pub(crate) fn predefined_attribute(designator: &str) -> bool {
    PREDEFINED_ATTRIBUTES.contains(&designator)
}

/// Resolve the context clause, declarations and configuration items of a
/// design unit. Bodies are resolved separately by [`resolve_body_query`].
#[salsa::tracked(returns(clone))]
pub fn resolve_unit_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    ast: FileAstId,
) -> Arc<Resolved> {
    db.note_execution("resolve_unit");
    let unit = UnitSource { file, ast };
    let arena = Arena::Unit(unit);
    let mut w = Walker::new(db, project, arena);
    w.imports_of_arena();
    w.duplicates();
    w.completions();
    w.declarations();
    w.unit_regions(unit);
    w.targets(unit);
    Arc::new(w.finish())
}

/// Resolve the statements and local declarations of one body.
#[salsa::tracked(returns(clone))]
pub fn resolve_body_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: BodyKey,
) -> Arc<Resolved> {
    db.note_execution("resolve_body");
    let id = join(file, unit_ast, key);
    let arena = Arena::Body(id);
    let mut w = Walker::new(db, project, arena);
    w.imports_of_arena();
    w.duplicates();
    w.completions();
    w.declarations();
    let body = hir::body(db, id);
    let top = match id {
        BodyId::Concurrent(u) => Frame::new(Arena::Unit(u), ItemTree::ROOT, Pos::END),
        _ => Frame::new(arena, ItemTree::ROOT, Pos::END),
    };
    if let Some(crate::hir::Sensitivity::List(list)) = &body.sensitivity {
        for &e in list {
            w.expr(e, top);
        }
    }
    w.body = Some(body.clone());
    w.statements(&body.top, top);
    Arc::new(w.finish())
}

/// What a denoting name gives to an enclosing name.
#[derive(Debug, Clone)]
enum Den {
    /// Unresolved and already reported: suppress further diagnostics.
    Silent,
    /// An object, value or call: a selected suffix is typed later.
    Value,
    Defs(Vec<Def>),
}

/// Whether a function, whether a body, the parameter type marks and the
/// result type mark, resolved.
type Profile = (bool, bool, Vec<Def>, Option<Def>);

/// What kind of entity a name must denote at its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Want {
    Value,
    Type,
    Component,
    /// An entity, configuration or package unit name the index reports.
    Unit,
    /// The uninstantiated package of a package instantiation or interface
    /// package in a declarative part or interface list (LRM 4.9, 6.5.5),
    /// which the index does not see.
    Package,
    Label,
    /// A resolution function.
    Function,
    /// The callee of a procedure call statement.
    Procedure,
    /// The name of a labelled concurrent statement without map aspects: a
    /// component or a procedure (LRM 11.4, 11.7.1).
    ComponentOrProcedure,
    /// A whole operand of an expression: a value, not a type, package,
    /// label or procedure.
    Expression,
    /// The prefix of a function call, indexed name or conversion in an
    /// operand.
    Callee,
}

/// The interface a named association's formal belongs to.
enum Formals {
    /// The callee is chosen by overload resolution.
    Deferred,
    /// The interface elements of the instantiated unit.
    Known(Vec<(Name, Def)>, String),
    /// The parameters of each subprogram a call can be of, where they are
    /// known; the callee is left to overload resolution too.
    Call(Vec<Vec<(Name, Def)>>),
    /// The target did not resolve: no diagnostics.
    Unknown,
}

struct Walker<'a> {
    db: &'a dyn Db,
    project: Project,
    arena: Arena,
    exprs: Exprs,
    items: Items,
    table: Arc<Table>,
    /// The same item tree and table, for lookups from places of this arena.
    own: Held<'a>,
    body: Option<Arc<Body>>,
    /// The local ports and generics of a component, searched first for the
    /// actuals of a binding indication.
    overlay: Option<Frame>,
    /// The formals visible where an index or slice of a formal part is
    /// written, which hide every other declaration of the name (LRM 12.3).
    formals: Vec<(Name, Def)>,
    /// The generics and ports of the block statement whose maps are being
    /// resolved: a formal part of either map sees both (LRM 12.3 o).
    header: Vec<(Name, Def)>,
    /// The loop statements enclosing the statement being walked.
    loops: Vec<StmtId>,
    /// Declarations reported as duplicates, which need no completion.
    duplicated: FastSet<DeclId>,
    /// Names resolved inside a construct whose own name failed: their
    /// diagnostics would repeat that failure.
    quiet: bool,
    /// The place the name being resolved is looked up from.
    here: Option<Frame>,
    /// The port or parameter interface list whose declaration is being
    /// resolved: its kind and the region that holds its entries.
    interface: Option<(ListKind, RegionId)>,
    out: Resolved,
}

impl<'a> Walker<'a> {
    fn new(db: &'a dyn Db, project: Project, arena: Arena) -> Self {
        let exprs = exprs(db, arena);
        let items = items(db, arena);
        let table = table(db, arena);
        Self {
            db,
            project,
            arena,
            exprs,
            own: Held::filled(db, arena, items.clone(), table.clone()),
            items,
            table,
            body: None,
            overlay: None,
            formals: Vec::new(),
            header: Vec::new(),
            loops: Vec::new(),
            duplicated: Default::default(),
            quiet: false,
            here: None,
            interface: None,
            out: Resolved::default(),
        }
    }

    fn finish(mut self) -> Resolved {
        let issues = super::deferred::deferred_issues(
            self.db,
            self.project,
            self.arena,
            &self.items,
            &self.exprs,
            &self.out.uses,
            |d| self.kind_of(d),
        );
        self.out.issues.extend(issues);
        self.out
    }

    /// What a simple name denotes at a place.
    fn resolve_name(&self, f: Frame, n: &Name) -> Arc<Visible> {
        super::visible::resolve_name_in(self.db, self.project, f, n, &self.own)
    }

    /// The kind of the declaration a definition denotes: from this arena's
    /// own item tree for its own declarations, which this resolution reads
    /// already, and through [`decl_kind`] for those of other arenas.
    fn kind_of(&self, def: &Def) -> Option<DeclKind> {
        match def {
            Def::Decl(k) if k.instance.is_none() && k.arena == self.arena => {
                let d = self.table.find(k)?;
                Some(self.items.tree().decl(d).kind.clone())
            }
            _ => decl_kind(self.db, def),
        }
    }

    fn record(&mut self, site: Site, name: &Name, res: Res) {
        // A design unit naming itself through its library: it would have to
        // be analysed before itself (LRM 13.5). Its simple name, which
        // denotes the enclosing unit, is fine.
        if let (Res::Def(Def::Unit(u)), Site::Expr(_, e)) = (&res, &site)
            && *u == self.arena.unit()
            && matches!(self.exprs.expr(*e), Expr::Selected { .. })
        {
            let unit = super::data::unit_id(self.db, *u)
                .map_or_else(|| name.to_string(), |id| id.to_string());
            self.issue(
                crate::index::code::DEPENDENCY_CYCLE,
                site.clone(),
                format!("design unit {unit} depends on itself"),
            );
        }
        if let (Some(list), Res::Def(def)) = (self.interface, &res)
            && self.in_interface(list, def)
        {
            self.issue(code::OWN_LIST, site.clone(), own_list_message(name, list.0));
        }
        self.out.uses.push(NameUse {
            site,
            name: name.clone(),
            res,
            at: self.here,
        });
    }

    /// Whether `def` is an interface object of the list `list`.
    fn in_interface(&self, (list, region): (ListKind, RegionId), def: &Def) -> bool {
        let Def::Decl(k) = def else { return false };
        k.arena == self.arena
            && k.instance.is_none()
            && self.table.find(k).is_some_and(|d| {
                own_names_barred(&self.items.tree().decl(d).kind) == Some(list)
                    && self.table.at[d.0 as usize].0 == region
            })
    }

    fn issue(&mut self, code: &'static str, site: Site, message: String) {
        if self.quiet {
            return;
        }
        self.out.issues.push(Issue {
            code,
            site,
            message,
            related: Vec::new(),
        });
    }

    fn expr_site(&self, e: ExprId) -> Site {
        Site::Expr(self.arena, e)
    }

    // Use clauses and duplicates.

    fn imports_of_arena(&mut self) {
        let n = self.items.tree().regions.len();
        for r in 0..n {
            let scope = ScopeId {
                arena: self.arena,
                region: RegionId(r as u32),
            };
            if self.table.region(scope.region).uses.is_empty() {
                continue;
            }
            let imports = region_imports(self.db, self.project, scope);
            self.out.uses.extend(imports.uses.iter().cloned());
            self.out.issues.extend(imports.issues.iter().cloned());
        }
    }

    fn duplicates(&mut self) {
        let held = self.items.clone();
        let tree = held.tree();
        let t = self.table.clone();
        for (r, rt) in t.regions.iter().enumerate() {
            if rt.transparent && !self.is_record(RegionId(r as u32)) {
                continue;
            }
            // Only a name declared more than once can have a duplicate.
            let mut several: Vec<_> = rt
                .names
                .iter()
                .filter(|(_, list)| {
                    list.iter()
                        .filter(|i| matches!(i.def, ItemDef::Decl(_)))
                        .nth(1)
                        .is_some()
                })
                .collect();
            several.sort_unstable_by(|a, b| a.0.cmp(b.0));
            for (name, list) in several {
                let decls: Vec<DeclId> = list
                    .iter()
                    .filter_map(|i| match i.def {
                        ItemDef::Decl(d) => Some(d),
                        _ => None,
                    })
                    .collect();
                // Homographs among subprograms by resolved profile; other
                // clashes by kind.
                let mut profiles: FastMap<Profile, DeclId> = FastMap::default();
                // The literals of one type definition are distinct (LRM
                // 5.2.2.1); those of two types overload.
                let mut literals: FastMap<crate::hir::Src, DeclId> = FastMap::default();
                let mut plains: Vec<DeclId> = Vec::new();
                let mut first_overloadable: Option<DeclId> = None;
                // A sole overloadable declaration of the name has no
                // homograph to compare profiles with.
                let homographs = decls
                    .iter()
                    .filter(|&&d| overloadable(&tree.decl(d).kind))
                    .count()
                    > 1;
                for &later in &decls {
                    let kind = &tree.decl(later).kind;
                    let by_kind = plains
                        .iter()
                        .copied()
                        .find(|&e| clashes(&tree.decl(e).kind, kind));
                    let earlier = if overloadable(kind) {
                        let same_type = (homographs && *kind == DeclKind::EnumLiteral)
                            .then(|| match literals.entry(tree.decl(later).src) {
                                std::collections::hash_map::Entry::Occupied(e) => Some(*e.get()),
                                std::collections::hash_map::Entry::Vacant(v) => {
                                    v.insert(later);
                                    None
                                }
                            })
                            .flatten();
                        let by_profile = homographs
                            .then(|| self.profile(later))
                            .flatten()
                            .and_then(|p| match profiles.entry(p) {
                                std::collections::hash_map::Entry::Occupied(e) => Some(*e.get()),
                                std::collections::hash_map::Entry::Vacant(v) => {
                                    v.insert(later);
                                    None
                                }
                            });
                        first_overloadable.get_or_insert(later);
                        by_kind.or(same_type).or(by_profile)
                    } else {
                        plains.push(later);
                        by_kind.or(first_overloadable)
                    };
                    if let Some(earlier) = earlier {
                        let kinds = (&tree.decl(earlier).kind, &tree.decl(later).kind);
                        self.duplicate(name, later, Site::Decl(self.key(earlier)), kinds);
                    }
                }
            }
        }
        // The alternative labels of one if or case generate statement are
        // distinct (LRM 11.8).
        let mut seen: FastMap<(FileAstId, Name), RegionId> = FastMap::default();
        for (r, region) in tree.regions.iter().enumerate() {
            let r = RegionId(r as u32);
            let (Owner::Alternative { label: Some(l), .. }, Some(a)) =
                (&region.owner, tree.alternative(r))
            else {
                continue;
            };
            let scope = |region| ScopeId {
                arena: self.arena,
                region,
            };
            match seen.entry((a.statement, l.clone())) {
                std::collections::hash_map::Entry::Vacant(v) => {
                    v.insert(r);
                }
                std::collections::hash_map::Entry::Occupied(o) => {
                    self.out.issues.push(Issue {
                        code: code::DUPLICATE_LABEL,
                        site: Site::Alternative(scope(r)),
                        message: format!(
                            "alternative label {l} is already used in this generate statement"
                        ),
                        related: vec![(
                            Site::Alternative(scope(*o.get())),
                            "first used here".to_owned(),
                        )],
                    });
                }
            }
        }
        // A region that extends another: an architecture its entity, a
        // package body its package, a subprogram body its specification.
        let partner = self.partner_region();
        if let Some((arena, region)) = partner {
            let other = table(self.db, arena);
            let other_items = items(self.db, arena);
            let lookup = other
                .lookup
                .get(region.0 as usize)
                .copied()
                .unwrap_or(region);
            let root = t.region(ItemTree::ROOT).clone();
            for (name, list) in root.sorted_names() {
                let Some(theirs) = other.region(lookup).names.get(name) else {
                    continue;
                };
                for item in list {
                    let ItemDef::Decl(d) = item.def else { continue };
                    let ours = &tree.decl(d).kind;
                    let clash = theirs.iter().find_map(|i| match i.def {
                        ItemDef::Decl(o) => {
                            let k = &other_items.tree().decl(o).kind;
                            (clashes(k, ours) && !completes(k, ours)).then_some(o)
                        }
                        _ => None,
                    });
                    if let Some(o) = clash
                        && let Some(key) = other.key(o)
                    {
                        let k = other_items.tree().decl(o).kind.clone();
                        self.duplicate(name, d, Site::Decl(key.clone()), (&k, ours));
                    }
                }
            }
        }
    }

    /// Every subprogram declaration, deferred constant and protected type
    /// declaration whose completion belongs to a region of this arena has
    /// one there (LRM 4.2, 4.3, 4.7, 5.6.3), and the completion conforms
    /// to it (LRM 4.10). A package with no body in the project is not
    /// checked: its body may be analysed into the library later.
    fn completions(&mut self) {
        let held = self.items.clone();
        let tree = held.tree();
        // An incomplete type is completed by a full type declaration later
        // in the same declarative part (LRM 5.4.2); a completed one shares
        // its key with the full declaration.
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            if !matches!(decl.kind, DeclKind::Type(TypeKind::Incomplete))
                || self.duplicated.contains(&d)
            {
                continue;
            }
            if let (Some(name), Some(key)) = (&decl.name, self.table.key(d).cloned())
                && self.table.find(&key) == Some(d)
            {
                self.missing(
                    key,
                    format!("incomplete type {name} has no full declaration"),
                );
            }
        }
        // (arena and region of the declarations, region of their
        // completions here, whether the completion region is the same).
        let mut pairs: Vec<(Arena, RegionId, RegionId, bool)> = Vec::new();
        for (i, region) in tree.regions.iter().enumerate() {
            let r = RegionId(i as u32);
            let holds = match &region.owner {
                Owner::Interface(_) => false,
                Owner::Unit(kind) => !matches!(kind, UnitKind::Package | UnitKind::PackageInstance),
                Owner::Decl(d) => !matches!(
                    tree.decl(*d).kind,
                    DeclKind::Package { .. }
                        | DeclKind::Type(TypeKind::Protected | TypeKind::Record)
                        | DeclKind::Component
                ),
                _ => true,
            };
            if holds {
                pairs.push((self.arena, r, r, true));
            }
        }
        if let Arena::Unit(u) = self.arena
            && unit_kind(self.db, u) == Some(UnitKind::PackageBody)
            && let Some(p) = extended_unit(self.db, self.project, u, UnitKind::PackageBody)
        {
            pairs.push((Arena::Unit(p), ItemTree::ROOT, ItemTree::ROOT, false));
        }
        // Nested package bodies and protected type bodies complete the
        // declaration of their name in the same region, or for a body in a
        // package body, in the package, at any depth of nesting.
        for (i, decl) in tree.decls.iter().enumerate() {
            let spec = match decl.kind {
                DeclKind::PackageBody => is_package,
                DeclKind::Type(TypeKind::ProtectedBody) => is_protected,
                _ => continue,
            };
            let (Some(name), Some(body_region)) = (&decl.name, decl.region) else {
                continue;
            };
            let parent = self.frame_of(DeclId(i as u32)).scope.region;
            let protected = matches!(decl.kind, DeclKind::Type(TypeKind::ProtectedBody));
            if protected && self.declared_in_primary(parent, name) {
                // One in an architecture whose entity declares the type is
                // the entity's missing body, reported there.
                continue;
            }
            if let Some((arena, s)) = self.completed_decl(tree, DeclId(i as u32), spec) {
                let st = items(self.db, arena);
                if let Some(r) = st.tree().decl(s).region {
                    pairs.push((arena, r, body_region, false));
                }
                self.out
                    .specs
                    .push((self.key(DeclId(i as u32)), self.key_in(arena, s)));
            } else if protected {
                // A protected type body completes a protected type
                // declaration of its region (LRM 5.6.3).
                let site = Site::Decl(self.key(DeclId(i as u32)));
                self.issue(
                    code::UNDECLARED,
                    site,
                    format!("no protected type {name} is declared for this protected type body"),
                );
            }
        }
        for (arena, spec_region, body_region, same) in pairs {
            self.complete(tree, arena, spec_region, body_region, same);
        }
    }

    fn complete(
        &mut self,
        tree: &ItemTree,
        arena: Arena,
        spec_region: RegionId,
        body_region: RegionId,
        same: bool,
    ) {
        let spec_items = items(self.db, arena);
        let st = spec_items.tree();
        let spec_table = table(self.db, arena);
        // The declarations of the body region by designator, in order. An
        // attribute specification has the name of its attribute and declares
        // nothing (LRM 7.2).
        let mut by_name: FastMap<&Name, Vec<DeclId>> = FastMap::default();
        for e in &tree.region(body_region).entries {
            if let EntryKind::Decl(d) = e.kind
                && !matches!(tree.decl(d).kind, DeclKind::AttributeSpec { .. })
                && let Some(name) = &tree.decl(d).name
            {
                by_name.entry(name).or_default().push(d);
            }
        }
        let mut used: FastSet<DeclId> = FastSet::default();
        // The base types of each body that is one of many of its designator.
        let mut bases = FastMap::default();
        for e in &st.region(spec_region).entries {
            let EntryKind::Decl(s) = e.kind else { continue };
            if arena == self.arena && self.duplicated.contains(&s) {
                continue;
            }
            let sd = st.decl(s);
            let Some(name) = &sd.name else { continue };
            let bodies = by_name.get(name).map_or(&[][..], Vec::as_slice);
            self.db.note_steps("completion candidate", bodies.len());
            let after = |b: DeclId| !same || tree.decl(b).ordinal > sd.ordinal;
            let named = |b: &DeclId| tree.decl(*b).name.as_ref() == Some(name) && after(*b);
            let Some(spec_key) = spec_table.key(s).cloned() else {
                continue;
            };
            match sd.kind {
                DeclKind::Subprogram {
                    function,
                    form: crate::hir::SubprogramForm::Declaration,
                    ..
                } => {
                    let wanted = shape(st, s);
                    let kind = |b: &DeclId| {
                        matches!(tree.decl(*b).kind, DeclKind::Subprogram {
                            function: f,
                            form: crate::hir::SubprogramForm::Body,
                            ..
                        } if f == function)
                    };
                    let same_shape: Vec<DeclId> = bodies
                        .iter()
                        .copied()
                        .filter(named)
                        .filter(kind)
                        .filter(|&b| shape(tree, b) == wanted)
                        .collect();
                    let (db, project) = (self.db, self.project);
                    let ours = (same_shape.len() > FEW)
                        .then(|| mark_bases(db, project, arena, s))
                        .flatten();
                    let same_shape: Vec<DeclId> = same_shape
                        .into_iter()
                        .filter(|&b| {
                            let theirs = ours.as_ref().and_then(|_| {
                                let of = || mark_bases(db, project, self.arena, b);
                                bases.entry(b).or_insert_with(of).as_ref()
                            });
                            match (&ours, theirs) {
                                (Some(x), Some(y)) => x == y,
                                _ => alike(db, project, &self.key(b), &spec_key),
                            }
                        })
                        .collect();
                    // Prefer a body that conforms: of two specifications
                    // with one shape, each takes its own body.
                    let free: Vec<DeclId> = same_shape
                        .iter()
                        .copied()
                        .filter(|b| !used.contains(b))
                        .collect();
                    let body = free
                        .iter()
                        .copied()
                        .find(|&b| conforming(self.db, &self.key(b), &spec_key))
                        .or_else(|| free.first().copied())
                        .or_else(|| {
                            // A body whose marks are spelled differently but
                            // denote the same base types is this
                            // subprogram's body, written nonconformingly
                            // (LRM 4.10, 12.3).
                            if !same_shape.is_empty() {
                                return None;
                            }
                            let ours = mark_bases(self.db, self.project, arena, s)?;
                            bodies
                                .iter()
                                .copied()
                                .filter(named)
                                .filter(kind)
                                .filter(|b| !used.contains(b))
                                .find(|&b| {
                                    mark_bases(self.db, self.project, self.arena, b).as_ref()
                                        == Some(&ours)
                                })
                        });
                    match body {
                        // Already the body of an earlier specification of
                        // this shape: this one is a duplicate, reported as
                        // such.
                        None if !same_shape.is_empty() => {}
                        // A foreign subprogram is implemented outside VHDL
                        // (LRM 4.3, 20.2.4).
                        None if self.is_foreign(arena, spec_region, s) => {}
                        None => {
                            let what = if function { "function" } else { "procedure" };
                            self.missing(spec_key, format!("{what} {name} has no body"));
                        }
                        Some(b) => {
                            used.insert(b);
                            self.out.specs.push((self.key(b), spec_key.clone()));
                            self.conforms(b, &spec_key, || {
                                format!("the body of {name} does not conform to its declaration")
                            });
                        }
                    }
                }
                DeclKind::Constant { deferred: true } if !same => {
                    let full = bodies.iter().copied().filter(named).find(|&b| {
                        matches!(tree.decl(b).kind, DeclKind::Constant { deferred: false })
                    });
                    match full {
                        // One whose value a syntax error lost is reported
                        // as that.
                        None if matches!(
                            exprs(self.db, arena).decl(s),
                            DeclData::Object { init: Some(_), .. }
                        ) => {}
                        None => self.missing(
                            spec_key,
                            format!("deferred constant {name} has no full declaration"),
                        ),
                        Some(b) => self.conforms(b, &spec_key, || {
                            format!(
                                "the subtype of constant {name} does not conform to its deferred declaration"
                            )
                        }),
                    }
                }
                DeclKind::Type(TypeKind::Protected) => {
                    let mut found = bodies.iter().copied().filter(named).filter(|&b| {
                        matches!(tree.decl(b).kind, DeclKind::Type(TypeKind::ProtectedBody))
                    });
                    let Some(first) = found.next() else {
                        self.missing(spec_key, format!("protected type {name} has no body"));
                        continue;
                    };
                    // One body for each declaration (LRM 5.6.1).
                    for later in found {
                        self.second_body(name, later, first);
                    }
                }
                _ => {}
            }
        }
    }

    /// Report `later`, a body of the protected type `name` whose body is
    /// `first`.
    fn second_body(&mut self, name: &Name, later: DeclId, first: DeclId) {
        self.out.issues.push(Issue {
            code: code::DUPLICATE,
            site: Site::Decl(self.key(later)),
            message: format!("protected type {name} already has a body (LRM 5.6.1)"),
            related: vec![(Site::Decl(self.key(first)), "first body here".to_owned())],
        });
    }

    /// The key of declaration `d` of `arena`.
    fn key_in(&self, arena: Arena, d: DeclId) -> super::DeclKey {
        if arena == self.arena {
            return self.key(d);
        }
        table(self.db, arena)
            .key(d)
            .cloned()
            .unwrap_or_else(|| self.key(d))
    }

    /// The declaration that declaration `d` of this arena, a package body
    /// or protected type body, completes: the declaration of its name and
    /// kind `spec` in its own region, or in the region that region
    /// completes.
    fn completed_decl(
        &self,
        tree: &ItemTree,
        d: DeclId,
        spec: fn(&DeclKind) -> bool,
    ) -> Option<(Arena, DeclId)> {
        let name = tree.decl(d).name.as_ref()?;
        let parent = self.frame_of(d).scope.region;
        if let Some(s) = find_named(tree, parent, name, spec) {
            return Some((self.arena, s));
        }
        let (arena, r) = self.completed_region(tree, parent)?;
        let it = items(self.db, arena);
        find_named(it.tree(), r, name, spec).map(|s| (arena, s))
    }

    /// The region that region `r` of this arena completes or extends: for
    /// the root of a package body, the package; for the root of an
    /// architecture, its entity; for a nested package body, the region of
    /// the package it completes, following enclosing package bodies
    /// outward (LRM 4.8, 12.1).
    fn completed_region(&self, tree: &ItemTree, r: RegionId) -> Option<(Arena, RegionId)> {
        if r == ItemTree::ROOT {
            return match self.arena {
                Arena::Unit(u)
                    if matches!(
                        unit_kind(self.db, u),
                        Some(UnitKind::PackageBody | UnitKind::Architecture)
                    ) =>
                {
                    self.partner_region()
                }
                _ => None,
            };
        }
        let Owner::Decl(d) = tree.region(r).owner else {
            return None;
        };
        if !matches!(tree.decl(d).kind, DeclKind::PackageBody) {
            return None;
        }
        let (arena, s) = self.completed_decl(tree, d, is_package)?;
        let region = items(self.db, arena).tree().decl(s).region?;
        Some((arena, region))
    }

    /// Whether the entity an architecture extends declares a protected
    /// type `name`, for a body in the architecture's root region.
    fn declared_in_primary(&self, region: RegionId, name: &Name) -> bool {
        let architecture = matches!(self.arena, Arena::Unit(u)
            if unit_kind(self.db, u) == Some(UnitKind::Architecture));
        if region != ItemTree::ROOT || !architecture {
            return false;
        }
        let Some((arena, r)) = self.partner_region() else {
            return false;
        };
        let it = items(self.db, arena);
        find_named(it.tree(), r, name, |k| {
            matches!(k, DeclKind::Type(TypeKind::Protected))
        })
        .is_some()
    }

    fn missing(&mut self, key: super::DeclKey, message: String) {
        self.out.issues.push(Issue {
            code: code::MISSING_COMPLETION,
            site: Site::Decl(key),
            message,
            related: Vec::new(),
        });
    }

    /// Whether an attribute specification in `region` of `arena`, which
    /// declares the subprogram `s` there, decorates it with FOREIGN of package
    /// STANDARD (LRM 7.2, 16.3).
    fn is_foreign(&self, arena: Arena, region: RegionId, s: DeclId) -> bool {
        let it = items(self.db, arena);
        let tree = it.tree();
        let subprogram = tree.decl(s);
        let DeclKind::Subprogram { function, .. } = subprogram.kind else {
            return false;
        };
        let data = exprs(self.db, arena);
        tree.region(region).entries.iter().any(|e| {
            let EntryKind::Decl(d) = e.kind else {
                return false;
            };
            let spec = tree.decl(d);
            let DeclKind::AttributeSpec {
                class: Some(class),
                entities,
            } = &spec.kind
            else {
                return false;
            };
            let named = spec.name.as_ref().is_some_and(|n| n.as_str() == "foreign");
            let of_class = match class {
                EntityClass::Function => function,
                EntityClass::Procedure => !function,
                _ => false,
            };
            if !named || !of_class || spec.ordinal < subprogram.ordinal {
                return false;
            }
            let covered = match (entities, data.decl(d)) {
                (Entities::Others | Entities::All, _) => true,
                (Entities::List(list), DeclData::AttributeSpec { signatures, .. }) => {
                    list.iter().zip(signatures).any(|((name, _), signature)| {
                        (signature.as_ref())
                            .is_none_or(|g| self.may_match((arena, d), g, None, (arena, s)))
                            && (*name == subprogram.name
                                || self.names_by_alias(arena, region, (d, name), s))
                    })
                }
                _ => false,
            };
            covered
                && self
                    .resolved_at(arena, d, &[Name::new("foreign")])
                    .is_some_and(
                        |k| matches!(k, Def::Decl(k) if super::is_standard_foreign(self.db, &k)),
                    )
        })
    }

    /// Whether the entity designator `name` of the specification `d` in
    /// `region` of `arena` is an alias declared there of the subprogram `s`
    /// of that region, which the specification then decorates (LRM 6.6.1,
    /// 7.2), of another alias of it or not.
    fn names_by_alias(
        &self,
        arena: Arena,
        region: RegionId,
        (d, name): (DeclId, &Option<Name>),
        s: DeclId,
    ) -> bool {
        let held = items(self.db, arena);
        let tree = held.tree();
        let t = table(self.db, arena);
        let subprogram = t.key(s);
        let mut todo: Vec<super::DeclKey> = (tree.region(region).entries.iter())
            .filter_map(|e| match e.kind {
                EntryKind::Decl(a) if tree.decl(a).ordinal < tree.decl(d).ordinal => Some(a),
                _ => None,
            })
            .filter(|&a| {
                tree.decl(a).name == *name
                    && matches!(
                        tree.decl(a).kind,
                        DeclKind::Alias {
                            signature: true,
                            ..
                        }
                    )
            })
            .filter_map(|a| t.key(a).cloned())
            .collect();
        let mut seen: FastSet<super::DeclKey> = FastSet::default();
        while let Some(k) = todo.pop() {
            if !seen.insert(k.clone()) {
                continue;
            }
            let Some((_, a)) = decl_of(self.db, &k) else {
                continue;
            };
            let data = exprs(self.db, k.arena);
            let DeclData::Alias {
                target,
                signature: Some(g),
                ..
            } = data.decl(a)
            else {
                continue;
            };
            if !self.may_match((k.arena, a), g, Some(&k), (arena, s)) {
                continue;
            }
            let Some(&(r, pos)) = table(self.db, k.arena).at.get(a.0 as usize) else {
                continue;
            };
            let at = Frame::new(k.arena, r, pos);
            let defs = name_path(&data, *target)
                .and_then(|p| resolve_overloads(self.db, self.project, at, &p));
            for def in defs.into_iter().flatten() {
                match seen_with(self.db, self.project, def, &k) {
                    Def::Decl(x) if Some(&x) == subprogram => return true,
                    def if self.names_subprogram(&def) => {
                        if let Def::Decl(x) = def {
                            todo.push(x);
                        }
                    }
                    _ => {}
                }
            }
        }
        false
    }

    /// What `path` denotes at the declaration `d` of `arena`.
    fn resolved_at(&self, arena: Arena, d: DeclId, path: &[Name]) -> Option<Def> {
        let &(region, pos) = table(self.db, arena).at.get(d.0 as usize)?;
        resolve_path(self.db, self.project, Frame::new(arena, region, pos), path)
    }

    /// Whether the signature `g` at the declaration `at` matches the profile
    /// of the subprogram `s` (LRM 4.5.3), each with its arena, as far as names
    /// tell: true where only typing can say what a type mark denotes. The
    /// signature of an alias `seen` through an instance is read as seen there.
    fn may_match(
        &self,
        at: (Arena, DeclId),
        g: &Signature,
        seen: Option<&super::DeclKey>,
        (arena, s): (Arena, DeclId),
    ) -> bool {
        let data = exprs(self.db, arena);
        let it = items(self.db, arena);
        let tree = it.tree();
        let parameters = tree.parameters(s);
        let DeclData::Subprogram { result, .. } = data.decl(s) else {
            return true;
        };
        if g.params.len() != parameters.len() || g.result.is_some() != result.is_some() {
            return false;
        }
        let base = |data: &Exprs, e: ExprId, (arena, at): (Arena, DeclId), seen| {
            let mark = match data.expr(e) {
                Expr::Subtype(si) => si.mark,
                _ => e,
            };
            let mut def = self.resolved_at(arena, at, &name_path(data, mark)?)?;
            if let Some(alias) = seen {
                def = seen_with(self.db, self.project, def, alias);
            }
            base_declaration(self.db, self.project, def)
        };
        let marks = exprs(self.db, at.0);
        let same = |written: ExprId, declared: ExprId, of: DeclId| match (
            base(&marks, written, at, seen),
            base(&data, declared, (arena, of), None),
        ) {
            (Some(a), Some(b)) => may_be_one(self.db, &a, &b),
            _ => true,
        };
        let mut parameters = g.params.iter().zip(parameters);
        parameters.all(|(&m, p)| match data.decl(p) {
            DeclData::Object { subtype, .. } => same(m, *subtype, p),
            _ => true,
        }) && (g.result.zip(*result)).is_none_or(|(m, r)| same(m, r, s))
    }

    /// Report a completion `b` of this arena that does not conform to the
    /// declaration `spec`.
    fn conforms(&mut self, b: DeclId, spec: &super::DeclKey, message: impl Fn() -> String) {
        let key = self.key(b);
        let (Some(ours), Some(theirs)) = (spec_tokens(self.db, &key), spec_tokens(self.db, spec))
        else {
            return;
        };
        if ours != theirs {
            let (code, message) = if same_but_pure(&ours, &theirs) {
                (
                    crate::base::strict::PURE_CONFORMANCE,
                    format!(
                        "the body of {} differs from its declaration only by the reserved \
                         word pure, so the two specifications do not conform (LRM 4.3, 4.10)",
                        key.name
                    ),
                )
            } else {
                (code::NONCONFORMING, message())
            };
            self.out.issues.push(Issue {
                code,
                site: Site::Decl(key),
                message,
                related: vec![(Site::Decl(spec.clone()), "declared here".to_owned())],
            });
        }
    }

    /// The parameter and result base type profile of a subprogram
    /// declaration, with each type mark resolved where it is written and
    /// followed through subtypes and aliases to its type, and whether it is
    /// a function and a body. Two specifications or two bodies of one
    /// region with equal profiles are homographs (LRM 4.5.1, 12.3). None
    /// when a mark does not resolve to one declaration, as for an attribute
    /// name.
    fn profile(&self, d: DeclId) -> Option<Profile> {
        let tree = self.items.tree();
        let decl = tree.decl(d);
        let DeclKind::Subprogram {
            function,
            form,
            generic,
            ..
        } = decl.kind
        else {
            return None;
        };
        let DeclData::Subprogram {
            result,
            uninstantiated: None,
            ..
        } = self.exprs.decl(d)
        else {
            return None;
        };
        let mark = |e: ExprId, f: Frame| -> Option<Def> {
            let path = match self.exprs.expr(e) {
                Expr::Subtype(si) if si.constraint.is_none() && si.resolution.is_none() => {
                    name_path(&self.exprs, si.mark)
                }
                _ => name_path(&self.exprs, e),
            }?;
            let def = resolve_path(self.db, self.project, f, &path)?;
            Some(super::visible::base_of(self.db, self.project, def))
        };
        let mut params = Vec::new();
        for e in &tree.region(decl.region?).entries {
            let EntryKind::Interface(l) = e.kind else {
                continue;
            };
            if tree.region(l).owner != Owner::Interface(ListKind::Parameter) {
                continue;
            }
            for p in &tree.region(l).entries {
                let EntryKind::Decl(p) = p.kind else {
                    return None;
                };
                let DeclData::Object { subtype, .. } = self.exprs.decl(p) else {
                    return None;
                };
                params.push(mark(*subtype, self.frame_of(p))?);
            }
        }
        let result = match result {
            // Its own generic types are visible there.
            Some(r) if generic => Some(mark(*r, Frame::new(self.arena, decl.region?, Pos::END))?),
            Some(r) => Some(mark(*r, self.frame_of(d))?),
            None => None,
        };
        let body = form == crate::hir::SubprogramForm::Body;
        Some((function, body, params, result))
    }

    fn is_record(&self, r: RegionId) -> bool {
        matches!(self.items.tree().regions.get(r.0 as usize).map(|x| &x.owner),
            Some(Owner::Decl(d)) if matches!(self.items.tree().decl(*d).kind, DeclKind::Type(TypeKind::Record)))
    }

    fn duplicate(
        &mut self,
        name: &Name,
        later: DeclId,
        earlier: Site,
        kinds: (&DeclKind, &DeclKind),
    ) {
        let label = matches!(kinds.0, DeclKind::Label(_)) || matches!(kinds.1, DeclKind::Label(_));
        let code = if label {
            code::DUPLICATE_LABEL
        } else {
            code::DUPLICATE
        };
        self.duplicated.insert(later);
        let site = Site::Decl(self.key(later));
        self.out.issues.push(Issue {
            code,
            site,
            message: format!("{name} is already declared in this declarative region"),
            related: vec![(earlier, "first declared here".to_owned())],
        });
    }

    fn key(&self, d: DeclId) -> super::DeclKey {
        self.table.key(d).cloned().unwrap_or(super::DeclKey {
            arena: self.arena,
            region: Arc::from([]),
            name: Name::new(""),
            which: super::Homograph {
                profile: Arc::from(""),
                nth: d.0,
            },
            instance: None,
        })
    }

    /// The region the root region of this arena extends, in another arena.
    fn partner_region(&self) -> Option<(Arena, RegionId)> {
        match self.arena {
            Arena::Unit(u) => {
                let kind = unit_kind(self.db, u)?;
                let p = extended_unit(self.db, self.project, u, kind)?;
                Some((Arena::Unit(p), ItemTree::ROOT))
            }
            Arena::Body(b @ BodyId::Subprogram(u, _)) => {
                let scope = crate::hir::body_scope(self.db, b);
                let parent = scope.parent.map_or(Arena::Unit(u), Arena::Body);
                let it = items(self.db, parent);
                Some((parent, it.tree().decl(scope.decl?).region?))
            }
            _ => None,
        }
    }

    // Declarations.

    fn frame_of(&self, d: DeclId) -> Frame {
        let (region, pos) = self
            .table
            .at
            .get(d.0 as usize)
            .copied()
            .unwrap_or((ItemTree::ROOT, Pos::END));
        Frame::new(self.arena, region, pos)
    }

    fn declarations(&mut self) {
        let held = self.items.clone();
        let tree = held.tree();
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            let shared = decl.sub > 0
                && matches!(
                    decl.kind,
                    DeclKind::Constant { .. }
                        | DeclKind::Signal(_)
                        | DeclKind::Variable { .. }
                        | DeclKind::File
                        | DeclKind::InterfaceObject { .. }
                        | DeclKind::Field
                );
            if shared {
                continue;
            }
            let f = self.frame_of(d);
            let data = self.exprs.decl(d).clone();
            let first = self.out.uses.len();
            self.interface = own_names_barred(&decl.kind).map(|list| (list, f.scope.region));
            self.declaration(d, &decl.kind, decl.region, &data, f);
            self.interface = None;
            if matches!(decl.kind, DeclKind::Constant { deferred: true })
                && matches!(data, DeclData::Object { init: None, .. })
            {
                self.constant_without_value(tree, d, first);
            }
        }
    }

    /// A constant declaration without a value declares a deferred constant,
    /// which only a package declaration may hold (LRM 6.4.2.2). A second
    /// declaration of the name is reported as that alone (DT0208), and a
    /// constant of a type that no constant can have by typing (DT0311). One
    /// whose value a syntax error lost is reported as that (DT0101).
    /// `first` is where the name uses of the declaration start.
    fn constant_without_value(&mut self, tree: &ItemTree, d: DeclId, first: usize) {
        let region = self.frame_of(d).scope.region;
        if super::deferred::is_region(tree, region, UnitKind::Package)
            || self.duplicated.contains(&d)
        {
            return;
        }
        if self.out.uses[first..].iter().any(|u| {
            matches!(&u.res, Res::Def(def) if matches!(
                self.kind_of(def),
                Some(DeclKind::Type(TypeKind::Protected | TypeKind::File | TypeKind::Access))
            ))
        }) {
            return;
        }
        let names: Vec<&str> = (d.0..d.0 + tree.list(d).len)
            .filter_map(|i| tree.decl(DeclId(i)).name.as_ref())
            .map(Name::as_str)
            .collect();
        self.issue(
            code::NO_VALUE,
            Site::Decl(self.key(d)),
            format!(
                "{} no value; only a package declaration can declare a deferred constant \
                 (LRM 6.4.2.2)",
                match names.as_slice() {
                    [one] => format!("constant {one} has"),
                    _ => format!("constants {} have", names.join(", ")),
                }
            ),
        );
    }

    /// Resolve the generic map `map` of the header of a nested package or a
    /// subprogram declared at `f` whose region is `own`: in that region, just
    /// after its generic list, as a library package's is (LRM 4.2.1, 4.7,
    /// 12.1, 12.2, 12.4).
    fn own_header_map(&mut self, map: &[Assoc], own: Option<RegionId>, f: Frame) {
        let formals = self.own_formals(own, ListKind::Generic);
        match own {
            Some(r) => {
                let pos = generic_list_ordinal(self.items.tree(), r).map_or(Pos::END, Pos::through);
                self.header_map(map, Frame::new(self.arena, r, pos), &formals);
            }
            None => self.assocs(map, f, &formals),
        }
    }

    /// Resolve the generic map `map` of a package header at `at`, just
    /// after the generic list, and check that no actual needs a
    /// generic of the header before it has a value.
    fn header_map(&mut self, map: &[Assoc], at: Frame, formals: &Formals) {
        let first = self.out.uses.len();
        self.assocs(map, at, formals);
        if let Formals::Known(generics, _) = formals {
            let issues = super::header_map::header_map_issues(
                self.arena,
                &self.exprs,
                generics,
                map,
                &self.out.uses[first..],
                |d| self.kind_of(d),
            );
            self.out.issues.extend(issues);
        }
    }

    /// Report a package instantiation or interface package at `f` of the
    /// kind `kind`, whose uninstantiated package `target` names, itself or
    /// through aliases (LRM 6.6.1), inside that package or its body. An
    /// instance of the package is equivalent to a generic-mapped package
    /// with the same text, in which the name of the uninstantiated package
    /// denotes the generic-mapped one (LRM 4.9): there the declaration
    /// would name a package that is not uninstantiated, which LRM 4.9 and
    /// 6.5.5 require.
    fn instantiates_enclosing(&mut self, target: ExprId, den: &Den, kind: &DeclKind, f: Frame) {
        let Den::Defs(defs) = den else { return };
        let [named] = defs.as_slice() else { return };
        let mut def = named.clone();
        // Whether a name in this unit names the unit through its library.
        let mut expanded = matches!(self.exprs.expr(target), Expr::Selected { .. });
        let mut seen: FastSet<super::DeclKey> = FastSet::default();
        while let Def::Decl(k) = &def
            && matches!(
                self.kind_of(&def),
                Some(DeclKind::Alias {
                    signature: false,
                    ..
                })
            )
            && seen.insert(k.clone())
        {
            let Some(next) = alias_target(self.db, self.project, k) else {
                return;
            };
            expanded = k.arena.unit() == self.arena.unit()
                && decl_of(self.db, k)
                    .and_then(|(_, d)| super::data::decl_target(self.db, k.arena, d))
                    .is_some_and(|p| p.len() > 1);
            def = next;
        }
        let (arena, region) = match &def {
            // Named through its library inside its own declaration, the
            // package is reported as depending on itself (DT0211).
            Def::Unit(u) if *u == self.arena.unit() && expanded => return,
            Def::Unit(u) => (Arena::Unit(*u), ItemTree::ROOT),
            Def::Decl(k) if k.instance.is_none() => {
                let Some((it, d)) = decl_of(self.db, k) else {
                    return;
                };
                let decl = it.tree().decl(d);
                let (true, Some(r)) = (is_package(&decl.kind), decl.region) else {
                    return;
                };
                (k.arena, r)
            }
            _ => return,
        };
        if chain(self.db, self.project, f)
            .iter()
            .any(|x| x.scope.arena == arena && x.scope.region == region)
        {
            let mut what = what(self.db, &def);
            if *named != def
                && let Def::Decl(k) = named
            {
                what = format!("{what}, which alias {} denotes,", k.name);
            }
            let site = self.expr_site(target);
            let message = if matches!(kind, DeclKind::InterfacePackage { .. }) {
                format!(
                    "an interface package inside {what} names that package: in an instance its \
                     name denotes the instance, not an uninstantiated package (LRM 4.9, 6.5.5)"
                )
            } else {
                format!(
                    "{what} is instantiated inside itself: in the instance its name denotes the \
                     instance, not an uninstantiated package (LRM 4.9)"
                )
            };
            self.issue(code::WRONG_KIND, site, message);
        }
    }

    fn declaration(
        &mut self,
        d: DeclId,
        kind: &DeclKind,
        own: Option<RegionId>,
        data: &DeclData,
        f: Frame,
    ) {
        let inner = own.map_or(f, |r| Frame::new(self.arena, r, Pos::END));
        match data {
            DeclData::None => {}
            DeclData::Object { subtype, init } => {
                self.type_mark(*subtype, f);
                if let Some(e) = init {
                    self.expr(*e, f);
                }
            }
            DeclData::File {
                subtype,
                open_kind,
                name,
            } => {
                self.type_mark(*subtype, f);
                for e in open_kind.iter().chain(name) {
                    self.expr(*e, f);
                }
            }
            DeclData::Subtype(e) => self.type_mark(*e, f),
            DeclData::Type(def) => self.type_def(def, f),
            DeclData::Alias {
                subtype,
                target,
                signature,
            } => {
                if let Some(s) = subtype {
                    self.type_mark(*s, f);
                }
                let den = self.name(*target, f, Want::Value);
                if let Some(sig) = signature {
                    self.signature(sig, f);
                }
                // An alias of a subprogram or enumeration literal needs a
                // signature (LRM 6.6.3 b).
                if signature.is_none()
                    && subtype.is_none()
                    && let Den::Defs(defs) = &den
                    && !defs.is_empty()
                    && defs.iter().all(|def| needs_signature(self.db, def))
                {
                    let name = self
                        .items
                        .tree()
                        .decl(d)
                        .name
                        .clone()
                        .unwrap_or(Name::new(""));
                    self.issue(
                        code::WRONG_KIND,
                        Site::Decl(self.key(d)),
                        format!(
                            "alias {name} of {} needs a signature",
                            what(self.db, &defs[0])
                        ),
                    );
                }
            }
            DeclData::Mark(e) => {
                if matches!(kind, DeclKind::Attribute) {
                    self.type_mark(*e, f);
                } else {
                    self.name(*e, f, Want::Value);
                }
            }
            DeclData::AttributeSpec { signatures, value } => {
                self.attribute_spec(d, kind, f);
                for sig in signatures.iter().flatten() {
                    self.signature(sig, f);
                }
                self.expr(*value, f);
            }
            DeclData::Subprogram {
                result,
                uninstantiated,
                signature,
                generic_map,
            } => {
                if let Some(r) = result {
                    self.type_mark(*r, inner);
                }
                let target = uninstantiated.map(|u| self.name(u, f, Want::Value));
                if let Some(sig) = signature {
                    match &target {
                        Some(Den::Defs(defs)) => self.instance_signature(sig, defs, f),
                        _ => self.signature(sig, f),
                    }
                }
                if let Some(map) = generic_map {
                    match &target {
                        Some(Den::Defs(defs)) => {
                            let formals = self.formals_of(defs, ListKind::Generic);
                            self.assocs(map, f, &formals);
                        }
                        Some(_) => self.assocs(map, f, &Formals::Unknown),
                        // A generic-mapped subprogram: its own generics.
                        None => self.own_header_map(map, own, f),
                    }
                }
            }
            DeclData::InterfaceSubprogram { result, default } => {
                if let Some(r) = result {
                    self.type_mark(*r, inner);
                }
                if let Some(e) = default {
                    self.name(*e, f, Want::Value);
                }
            }
            DeclData::Package {
                uninstantiated,
                generic_map,
            } => {
                let target = uninstantiated.map(|u| self.name(u, f, Want::Package));
                if let (
                    Some(u),
                    Some(den),
                    DeclKind::PackageInstance | DeclKind::InterfacePackage { .. },
                ) = (uninstantiated, &target, kind)
                {
                    self.instantiates_enclosing(*u, den, kind, f);
                }
                if let Some(map) = generic_map {
                    match &target {
                        Some(Den::Defs(defs)) => {
                            let formals = self.formals_of(defs, ListKind::Generic);
                            self.assocs(map, f, &formals);
                        }
                        Some(_) => self.assocs(map, f, &Formals::Unknown),
                        None => self.own_header_map(map, own, f),
                    }
                }
            }
            DeclData::Group {
                template,
                constituents,
            } => {
                self.name(*template, f, Want::Value);
                for &c in constituents {
                    self.name(c, f, Want::Value);
                }
            }
            DeclData::Disconnection {
                signals,
                mark,
                after,
            } => {
                if let Signals::List(list) = signals {
                    for &s in list {
                        self.expr(s, f);
                    }
                }
                self.type_mark(*mark, f);
                self.expr(*after, f);
            }
            DeclData::ConfigurationSpec { component, binding } => {
                let comp = self.component(*component, f);
                if let DeclKind::ConfigurationSpec {
                    instances: Instances::List(labels),
                } = kind
                {
                    for (i, label) in labels.iter().enumerate() {
                        let Some(label) = label else { continue };
                        let site = Site::Item(self.arena, d, i as u32);
                        if let Some(instance) = self.instance_label(f, label, site.clone()) {
                            self.instance_of(&instance, label, &comp, site);
                        }
                    }
                }
                self.binding_of(binding, f, &comp, None);
            }
            DeclData::Parameter(e) | DeclData::Unit(e) => self.expr(*e, f),
        }
    }

    fn type_def(&mut self, def: &TypeDef, f: Frame) {
        match def {
            TypeDef::Range(e) | TypeDef::Physical(e) => self.expr(*e, f),
            TypeDef::Array { indices, element } => {
                for index in indices {
                    match index {
                        Index::Unbounded(m) => self.type_mark(*m, f),
                        Index::Constrained(e) => self.expr(*e, f),
                    }
                }
                self.type_mark(*element, f);
            }
            TypeDef::Access(e) | TypeDef::File(e) => self.type_mark(*e, f),
            _ => {}
        }
    }

    fn signature(&mut self, sig: &Signature, f: Frame) {
        for &p in &sig.params {
            self.type_mark(p, f);
        }
        if let Some(r) = sig.result {
            self.type_mark(r, f);
        }
    }

    /// The signature in a subprogram instantiation whose name denotes `defs`.
    /// The formal generic types of the uninstantiated subprograms among these
    /// are visible by selection in it, and hide every other declaration of
    /// their names (LRM 12.3 r). Several subprograms can have one of a name:
    /// typing tells which the signature is of.
    fn instance_signature(&mut self, sig: &Signature, defs: &[Def], f: Frame) {
        let mut types: Vec<(Name, Def)> = Vec::new();
        for k in self.subprograms_of(defs) {
            if !super::is_uninstantiated_subprogram(self.db, &k) {
                continue;
            }
            let Some((it, d)) = decl_of(self.db, &k) else {
                continue;
            };
            let Some(r) = it.tree().decl(d).region else {
                continue;
            };
            let list = interface_of(self.db, k.arena, r, ListKind::Generic);
            types.extend(
                list.into_iter()
                    .filter(|(_, d)| matches!(self.kind_of(d), Some(DeclKind::InterfaceType))),
            );
        }
        for &e in sig.params.iter().chain(&sig.result) {
            let Expr::Name(n) = self.exprs.expr(e).clone() else {
                self.type_mark(e, f);
                continue;
            };
            let named: Vec<Def> = (types.iter())
                .filter(|(x, _)| *x == n)
                .map(|(_, d)| d.clone())
                .collect();
            let site = self.expr_site(e);
            match named.as_slice() {
                [] => self.type_mark(e, f),
                [one] => self.record(site, &n, Res::Def(one.clone())),
                _ => self.record(site, &n, Res::Overloaded(named.into())),
            }
        }
    }

    /// The subprograms among `defs`, each once, with those that an alias with
    /// a signature can denote, as far as names tell (LRM 6.6.3).
    fn subprograms_of(&self, defs: &[Def]) -> Vec<super::DeclKey> {
        let mut out = Vec::new();
        let mut seen: FastSet<Def> = FastSet::default();
        let mut todo: Vec<Def> = defs.iter().rev().cloned().collect();
        while let Some(def) = todo.pop() {
            let Def::Decl(k) = &def else { continue };
            if !seen.insert(def.clone()) {
                continue;
            }
            if matches!(self.kind_of(&def), Some(DeclKind::Subprogram { .. })) {
                out.push(k.clone());
                continue;
            }
            if !self.names_subprogram(&def) {
                continue;
            }
            let Some((_, a)) = decl_of(self.db, k) else {
                continue;
            };
            let data = exprs(self.db, k.arena);
            let DeclData::Alias { target, .. } = data.decl(a) else {
                continue;
            };
            let Some(&(r, pos)) = table(self.db, k.arena).at.get(a.0 as usize) else {
                continue;
            };
            let at = Frame::new(k.arena, r, pos);
            let named = name_path(&data, *target)
                .and_then(|p| resolve_overloads(self.db, self.project, at, &p));
            for def in named.into_iter().flatten() {
                todo.push(seen_with(self.db, self.project, def, k));
            }
        }
        out
    }

    /// The attribute designator and entity designators of an attribute
    /// specification (LRM 7.2).
    fn attribute_spec(&mut self, d: DeclId, kind: &DeclKind, f: Frame) {
        let held = self.items.clone();
        let tree = held.tree();
        let decl = tree.decl(d);
        if let Some(name) = &decl.name {
            let v = self.resolve_name(f, name);
            let site = Site::Decl(self.key(d));
            let attrs: Vec<Def> = v
                .candidates()
                .into_iter()
                .filter(|c| matches!(self.kind_of(c), Some(DeclKind::Attribute)))
                .collect();
            match attrs.as_slice() {
                [] => {
                    self.record(site.clone(), name, Res::Unresolved);
                    let code = if v.candidates().is_empty() {
                        code::UNDECLARED
                    } else {
                        code::WRONG_KIND
                    };
                    self.issue(code, site, format!("{name} is not a visible attribute"));
                }
                [one, ..] => self.record(site, name, Res::Def(one.clone())),
            }
        }
        let DeclKind::AttributeSpec {
            class,
            entities: Entities::List(list),
        } = kind
        else {
            return;
        };
        for (i, (designator, _)) in list.iter().enumerate() {
            let Some(designator) = designator else {
                continue;
            };
            let site = Site::Item(self.arena, d, i as u32);
            let defs = self.designated(f, designator, *class);
            // Each designator must denote a named entity of the class
            // (LRM 7.2).
            if let (Some(c), [first, ..]) = (class, defs.as_slice())
                && !defs.iter().any(|def| self.of_class(def, *c))
            {
                self.issue(
                    code::WRONG_KIND,
                    site.clone(),
                    format!(
                        "{designator} denotes {}, not a named entity of class {}",
                        match self.kind_of(first) {
                            Some(DeclKind::Type(k)) if names_subtype(k) => format!(
                                "the named subtype of an anonymous type declared as {}",
                                what(self.db, first)
                            ),
                            _ => what(self.db, first),
                        },
                        class_word(*c)
                    ),
                );
            }
            match defs.as_slice() {
                [] => {
                    self.record(site.clone(), designator, Res::Unresolved);
                    self.issue(
                        code::UNDECLARED,
                        site,
                        format!("{designator} is not declared in this declarative part"),
                    );
                }
                [one] => self.record(site, designator, Res::Def(one.clone())),
                _ => self.record(site, designator, Res::Overloaded(defs.into())),
            }
        }
    }

    /// Named entities an entity designator can denote: declarations
    /// immediately within the specification's declarative part, including
    /// its interface lists, the unit itself and statement labels.
    fn designated(
        &mut self,
        f: Frame,
        name: &Name,
        class: Option<crate::hir::EntityClass>,
    ) -> Vec<Def> {
        use crate::hir::EntityClass as C;
        let lookup = self
            .table
            .lookup
            .get(f.scope.region.0 as usize)
            .copied()
            .unwrap_or(f.scope.region);
        let mut out = Vec::new();
        let mut regions = vec![(self.arena, lookup)];
        if lookup == ItemTree::ROOT
            && let Some(p) = self.partner_region()
        {
            regions.push(p);
        }
        for (arena, region) in regions {
            let t = table(self.db, arena);
            if let Some(list) = t.region(region).names.get(name) {
                for item in list {
                    if matches!(item.def, ItemDef::Library(_) | ItemDef::Implicit(_)) {
                        continue;
                    }
                    // A specification follows the declaration of the
                    // entity it names (LRM 7.2). Statement labels are
                    // declared at the start of the declarative part, so they
                    // precede every specification.
                    let Some(def) = item_def(self.db, arena, item) else {
                        continue;
                    };
                    if arena == self.arena
                        && item.pos > f.pos
                        && matches!(item.def, ItemDef::Decl(_))
                    {
                        continue;
                    }
                    // An incomplete type and its full declaration are one
                    // named entity (LRM 5.4.2). No other two declarations of
                    // the region are, and nothing stands between these: a
                    // search of the whole list for each of many overloaded
                    // subprograms would be quadratic.
                    if out.last() != Some(&def) {
                        out.push(def);
                    }
                }
            }
        }
        // A design unit named in its own declarative part.
        if matches!(
            class,
            Some(C::Entity | C::Architecture | C::Configuration | C::Package)
        ) && let Arena::Unit(u) = self.arena
        {
            if stub(self.db, u).is_some_and(|s| s.name == *name) {
                out.retain(|d| matches!(d, Def::Unit(_)));
                if out.is_empty() {
                    out.push(Def::Unit(u));
                }
            } else if let Some((Arena::Unit(p), _)) = self.partner_region()
                && stub(self.db, p).is_some_and(|s| s.name == *name)
            {
                out = vec![Def::Unit(p)];
            }
        } else {
            out.retain(|d| !matches!(d, Def::Unit(_)));
        }
        out
    }

    /// Whether a named entity belongs to an entity class (LRM 7.2). Aliases
    /// and implicit declarations, whose class is that of what they denote,
    /// and the PSL classes are not checked.
    fn of_class(&self, def: &Def, class: crate::hir::EntityClass) -> bool {
        use crate::hir::EntityClass as C;
        use crate::hir::ObjectClass as O;
        let unit = |k: UnitKind| matches!(def, Def::Unit(u) if unit_kind(self.db, *u) == Some(k));
        let kind = match def {
            Def::Decl(_) => self.kind_of(def),
            Def::Unit(_) => None,
            _ => return true,
        };
        let object =
            |o: O| matches!(kind, Some(DeclKind::InterfaceObject { class, .. }) if class == o);
        match kind {
            Some(DeclKind::Alias { .. }) => return true,
            None if !matches!(def, Def::Unit(_)) => return true,
            _ => {}
        }
        match class {
            C::Entity => unit(UnitKind::Entity),
            C::Architecture => unit(UnitKind::Architecture),
            C::Configuration => unit(UnitKind::Configuration),
            C::Package => {
                unit(UnitKind::Package)
                    || unit(UnitKind::PackageInstance)
                    || matches!(
                        kind,
                        Some(DeclKind::Package { .. } | DeclKind::PackageInstance)
                    )
            }
            C::Procedure => matches!(
                kind,
                Some(
                    DeclKind::Subprogram {
                        function: false,
                        ..
                    } | DeclKind::InterfaceSubprogram {
                        function: false,
                        ..
                    }
                )
            ),
            C::Function => matches!(
                kind,
                Some(
                    DeclKind::Subprogram { function: true, .. }
                        | DeclKind::InterfaceSubprogram { function: true, .. }
                )
            ),
            // An integer, floating, physical or constrained array type
            // definition defines an anonymous type and a named subtype
            // (LRM 5.2.3.1, 5.2.4.1, 5.2.5.1, 5.3.2.1): its name denotes the
            // subtype.
            C::Type => {
                matches!(kind, Some(DeclKind::Type(_) | DeclKind::InterfaceType))
                    && !matches!(kind, Some(DeclKind::Type(k)) if names_subtype(k))
            }
            C::Subtype => {
                matches!(kind, Some(DeclKind::Subtype))
                    || matches!(kind, Some(DeclKind::Type(k)) if names_subtype(k))
            }
            C::Constant => matches!(kind, Some(DeclKind::Constant { .. })) || object(O::Constant),
            C::Signal => {
                matches!(kind, Some(DeclKind::Signal(_) | DeclKind::Guard)) || object(O::Signal)
            }
            C::Variable => matches!(kind, Some(DeclKind::Variable { .. })) || object(O::Variable),
            C::File => matches!(kind, Some(DeclKind::File)) || object(O::File),
            C::Component => matches!(kind, Some(DeclKind::Component)),
            C::Label => matches!(kind, Some(DeclKind::Label(_))),
            C::Literal => matches!(kind, Some(DeclKind::EnumLiteral)),
            C::Units => matches!(kind, Some(DeclKind::PhysicalUnit { .. })),
            C::Group => matches!(kind, Some(DeclKind::Group)),
            C::Property | C::Sequence => true,
        }
    }

    fn own_formals(&self, region: Option<RegionId>, list: ListKind) -> Formals {
        match region {
            Some(r) => Formals::Known(
                interface_of(self.db, self.arena, r, list),
                "this declaration".to_owned(),
            ),
            None => Formals::Unknown,
        }
    }

    // Regions of a unit: package instances, generic maps, configurations.

    fn unit_regions(&mut self, unit: UnitSource) {
        let held = self.items.clone();
        let tree = held.tree();
        for (i, region) in tree.regions.iter().enumerate() {
            let r = RegionId(i as u32);
            let data = self.exprs.region(r).clone();
            let f = Frame::new(self.arena, r, Pos::END);
            match (&region.owner, data) {
                (
                    _,
                    RegionData::Instance {
                        uninstantiated,
                        generic_map,
                    },
                ) => {
                    let target = self.name(uninstantiated, f, Want::Unit);
                    if let Some(map) = generic_map {
                        let formals = match &target {
                            Den::Defs(defs) => self.formals_of(defs, ListKind::Generic),
                            _ => Formals::Unknown,
                        };
                        self.assocs(&map, f, &formals);
                    }
                }
                (_, RegionData::GenericMap(map)) => {
                    let formals = Formals::Known(
                        interface_of(self.db, self.arena, r, ListKind::Generic),
                        "this package".to_owned(),
                    );
                    // The generic map of a package header follows its
                    // generic clause and precedes the package's declarative
                    // part (LRM 4.7), so neither the declarations nor the use
                    // clauses of that part are in scope there (LRM 12.2,
                    // 12.4): the map is resolved just after the generic list.
                    let at = generic_list_ordinal(tree, r)
                        .map_or(f, |o| Frame::new(self.arena, r, Pos::through(o)));
                    self.header_map(&map, at, &formals);
                }
                (
                    Owner::BlockConfiguration { name, .. },
                    RegionData::BlockConfiguration { index },
                ) => {
                    self.block_spec(unit, r, name.as_ref());
                    if let Some(e) = index {
                        self.block_index(r, name.as_ref(), e, f);
                    }
                }
                (Owner::BlockConfiguration { name, .. }, _) => {
                    self.block_spec(unit, r, name.as_ref())
                }
                (
                    Owner::ComponentConfiguration { instances, .. },
                    RegionData::ComponentConfiguration { component, binding },
                ) => {
                    let block = region.parent.and_then(|p| {
                        configured(
                            self.db,
                            self.project,
                            ScopeId {
                                arena: self.arena,
                                region: p,
                            },
                        )
                    });
                    // Inside a block configuration of a missing block,
                    // which is reported already, nothing more is.
                    self.quiet = block.is_none();
                    let comp = self.component(component, f);
                    if let Instances::List(labels) = instances {
                        for (k, label) in labels.iter().enumerate() {
                            let Some(label) = label else { continue };
                            let site = Site::RegionItem(
                                ScopeId {
                                    arena: self.arena,
                                    region: r,
                                },
                                k as u32,
                            );
                            match block {
                                Some(b) => {
                                    if let Some(i) = self.instance_label(b, label, site.clone()) {
                                        self.instance_of(&i, label, &comp, site);
                                    }
                                }
                                None => self.record(site, label, Res::Unresolved),
                            }
                        }
                    }
                    if let Some(b) = binding {
                        // Without an entity aspect the binding indication is
                        // incremental: its formals are those of the entity
                        // of the primary binding (LRM 7.3.2.1).
                        let primary = match b.aspect {
                            None => {
                                super::scope::primary_entity(self.db, self.project, self.arena, r)
                            }
                            Some(_) => None,
                        };
                        self.binding_of(&b, f, &comp, primary);
                    }
                    self.quiet = false;
                }
                _ => {}
            }
        }
    }

    fn block_spec(&mut self, _unit: UnitSource, r: RegionId, name: Option<&Name>) {
        let Some(name) = name else { return };
        let scope = ScopeId {
            arena: self.arena,
            region: r,
        };
        let site = Site::BlockSpec(scope);
        let held = self.items.clone();
        let tree = held.tree();
        let parent = tree.region(r).parent;
        let top = parent.is_some_and(|p| {
            matches!(
                tree.region(p).owner,
                Owner::Unit(_) | Owner::ComponentConfiguration { .. }
            )
        });
        if top {
            match configured(self.db, self.project, scope) {
                Some(f) => self.record(site, name, Res::Def(Def::Unit(f.scope.arena.unit()))),
                None => {
                    self.record(site.clone(), name, Res::Unresolved);
                    // The index reports a configuration's own architecture.
                    // Instances bound through a configuration, to open or to
                    // no entity are not fully bound, which elaboration
                    // reports (LRM 3.4.3, 7.3.2.2).
                    let bound = parent
                        .filter(|p| {
                            matches!(tree.region(*p).owner, Owner::ComponentConfiguration { .. })
                        })
                        .and_then(|p| super::scope::cc_entity(self.db, self.project, self.arena, p))
                        .and_then(|e| super::unit_id(self.db, e));
                    if let Some(id) = bound {
                        self.issue(
                            code::UNDECLARED,
                            site,
                            format!(
                                "no architecture {name} of the bound entity {}.{}",
                                id.library, id.primary
                            ),
                        );
                    }
                }
            }
            return;
        }
        let outer = parent.and_then(|p| {
            configured(
                self.db,
                self.project,
                ScopeId {
                    arena: self.arena,
                    region: p,
                },
            )
        });
        let Some(outer) = outer else {
            self.record(site, name, Res::Unresolved);
            return;
        };
        let defs = self.labels_of(outer, name, &[LabelClass::Block, LabelClass::Generate]);
        match defs.as_slice() {
            [one] if label_region(self.db, outer, name, None).is_some() => {
                self.record(site, name, Res::Def(one.clone()))
            }
            _ => {
                self.record(site.clone(), name, Res::Unresolved);
                self.issue(
                    code::UNDECLARED,
                    site,
                    format!("no block or generate statement labelled {name}"),
                );
            }
        }
    }

    /// The index of a block configuration: an alternative label of an if
    /// or case generate, or an expression of generate parameter values.
    fn block_index(&mut self, r: RegionId, name: Option<&Name>, e: ExprId, f: Frame) {
        let held = self.items.clone();
        let tree = held.tree();
        let outer = tree.region(r).parent.and_then(|p| {
            configured(
                self.db,
                self.project,
                ScopeId {
                    arena: self.arena,
                    region: p,
                },
            )
        });
        let generate = name.zip(outer).and_then(|(n, o)| {
            let alts = alternatives_of(self.db, o, n)?;
            let (_, d, _) = label_decl(self.db, o, n)?;
            let t = table(self.db, o.scope.arena);
            Some((t.key(d).cloned()?, alts))
        });
        let Some((key, alts)) = generate else {
            return self.expr(e, f);
        };
        let Expr::Name(label) = self.exprs.expr(e).clone() else {
            return self.expr(e, f);
        };
        let site = Site::Expr(self.arena, e);
        if alts.iter().any(|(_, l)| l.as_ref() == Some(&label)) {
            self.record(site, &label, Res::Def(Def::Alternative(key, label.clone())));
        } else {
            self.record(site.clone(), &label, Res::Unresolved);
            self.issue(
                code::UNDECLARED,
                site,
                format!(
                    "no alternative labelled {label} in generate statement {}",
                    key.name
                ),
            );
        }
    }

    /// Labels named `name` of the given classes declared immediately within
    /// the block of `f`; the first one when a label is duplicated.
    fn labels_of(&self, f: Frame, name: &Name, classes: &[LabelClass]) -> Vec<Def> {
        let it = items(self.db, f.scope.arena);
        let mut all = self.labels_in(f, name);
        all.retain(|d| {
            match d {
            Def::Decl(k) => decl_of(self.db, k).is_some_and(|(_, id)| {
                matches!(it.tree().decl(id).kind, DeclKind::Label(c) if classes.contains(&c))
            }),
            _ => false,
        }
        });
        all.truncate(1);
        all
    }

    /// Labels named `name` declared immediately within the block of `f`.
    fn labels_in(&self, f: Frame, name: &Name) -> Vec<Def> {
        let t = table(self.db, f.scope.arena);
        let it = items(self.db, f.scope.arena);
        let lookup = t
            .lookup
            .get(f.scope.region.0 as usize)
            .copied()
            .unwrap_or(f.scope.region);
        t.region(lookup)
            .names
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|i| match i.def {
                ItemDef::Decl(d) if matches!(it.tree().decl(d).kind, DeclKind::Label(_)) => {
                    t.key(d).cloned().map(Def::Decl)
                }
                _ => None,
            })
            .collect()
    }

    /// A label in an instantiation list: a component instantiation
    /// statement of the block of `f`.
    /// Check that the labelled statement of a configuration specification
    /// instantiates the specification's component (LRM 7.3.1).
    fn instance_of(&mut self, label: &Def, name: &Name, component: &Den, site: Site) {
        let (Def::Decl(k), Den::Defs(comp)) = (label, component) else {
            return;
        };
        let [comp] = comp.as_slice() else { return };
        // A component name of the wrong kind is reported already.
        if !matches!(self.kind_of(comp), Some(DeclKind::Component)) {
            return;
        }
        let Arena::Unit(unit) = k.arena else { return };
        let Some((it, d)) = decl_of(self.db, k) else {
            return;
        };
        if it.tree().decl(d).src != Src::Label {
            return;
        }
        let region = it.tree().region_of_decl(d);
        match super::data::instantiated_query(self.db, unit.file, unit.ast, region, k.name.clone())
        {
            super::data::Instantiated::Unit => self.issue(
                code::WRONG_KIND,
                site,
                format!("{name} instantiates a design entity, not a component"),
            ),
            super::data::Instantiated::Component(Some(path)) => {
                let at = Frame::new(k.arena, region, Pos::END);
                if let Some(other) = resolve_path(self.db, self.project, at, &path)
                    .and_then(|d| component_of(self.db, self.project, &d))
                    .map(Def::Decl)
                    && other != *comp
                {
                    self.issue(
                        code::WRONG_KIND,
                        site,
                        format!(
                            "{name} is an instance of {}, not of {}",
                            what(self.db, &other),
                            what(self.db, comp)
                        ),
                    );
                }
            }
            _ => {}
        }
    }

    fn instance_label(&mut self, f: Frame, label: &Name, site: Site) -> Option<Def> {
        let defs = self.labels_of(f, label, &[LabelClass::Statement]);
        match defs.as_slice() {
            [one] => {
                self.record(site, label, Res::Def(one.clone()));
                Some(one.clone())
            }
            _ => {
                self.record(site.clone(), label, Res::Unresolved);
                self.issue(
                    code::UNDECLARED,
                    site,
                    format!("no component instantiation labelled {label}"),
                );
                None
            }
        }
    }

    /// `primary`: the entity whose formals an incremental binding
    /// indication associates.
    fn binding_of(
        &mut self,
        binding: &Binding,
        f: Frame,
        component: &Den,
        primary: Option<UnitSource>,
    ) {
        let target = match &binding.aspect {
            Some(EntityAspect::Entity { name, architecture }) => {
                let d = self.name(*name, f, Want::Unit);
                if let (Some(arch), Den::Defs(defs)) = (architecture, &d) {
                    self.architecture(*name, defs, arch);
                }
                d
            }
            Some(EntityAspect::Configuration(name)) => self.name(*name, f, Want::Unit),
            _ => Den::Silent,
        };
        // Actuals denote the component's local generics and ports first.
        let saved = self.overlay;
        if let Den::Defs(defs) = component
            && let [Def::Decl(k)] = defs.as_slice()
            && let Some((it, d)) = decl_of(self.db, k)
            && let Some(r) = it.tree().decl(d).region
        {
            self.overlay = Some(Frame::new(k.arena, r, Pos::END));
        }
        for (map, list) in [
            (&binding.generic_map, ListKind::Generic),
            (&binding.port_map, ListKind::Port),
        ] {
            if let Some(map) = map {
                let formals = match (&target, &binding.aspect) {
                    (Den::Defs(defs), _) => self.formals_of(defs, list),
                    (_, None) if let Some(u) = primary => self.formals_of(&[Def::Unit(u)], list),
                    // Incremental binding (LRM 7.3.2.1): the formals belong
                    // to the entity of the primary binding, bound later.
                    (_, None) => Formals::Deferred,
                    _ => Formals::Unknown,
                };
                self.assocs(map, f, &formals);
            }
        }
        self.overlay = saved;
    }

    fn architecture(&mut self, entity_expr: ExprId, defs: &[Def], arch: &Name) {
        let site = Site::Arch(self.arena, entity_expr);
        let [Def::Unit(e)] = defs else {
            self.record(site, arch, Res::Unresolved);
            return;
        };
        let res = match super::data::unit_id(self.db, *e) {
            Some(id) => match lookup_unit(
                self.db,
                self.project,
                id.library.clone(),
                Expect::Architecture,
                id.primary.clone(),
                Some(arch.clone()),
            ) {
                UnitLookup::Found(_, source) => Res::Def(Def::Unit(source)),
                _ => Res::Unresolved,
            },
            None => Res::Unresolved,
        };
        // An architecture is bound at elaboration; a missing one is not a
        // diagnostic here (LRM 13.5).
        self.record(site, arch, res);
    }

    /// The entity of an architecture or configuration, after `of`.
    fn targets(&mut self, unit: UnitSource) {
        let Some(s) = stub(self.db, unit) else { return };
        let Some(target) = s.target.clone() else {
            return;
        };
        let entity = match s.kind {
            UnitKind::Architecture => extended_unit(self.db, self.project, unit, s.kind),
            UnitKind::Configuration => context_of(self.db, self.project, unit)
                .target
                .clone()
                .and_then(|id| {
                    match lookup_unit(
                        self.db,
                        self.project,
                        id.library,
                        Expect::Entity,
                        id.primary,
                        None,
                    ) {
                        UnitLookup::Found(_, source) => Some(source),
                        _ => None,
                    }
                }),
            _ => return,
        };
        let mut seg = 0;
        if let Some(lib) = &target.library {
            let actual = super::visible::actual_library(self.db, self.arena, lib);
            self.record(Site::Target(unit, 0), lib, Res::Def(Def::Library(actual)));
            seg = 1;
        }
        let res = entity.map_or(Res::Unresolved, |e| Res::Def(Def::Unit(e)));
        self.record(Site::Target(unit, seg), &target.name, res);
    }

    // Statements.

    fn statements(&mut self, ids: &[StmtId], f: Frame) {
        for &s in ids {
            self.statement(s, f);
        }
    }

    fn statement(&mut self, id: StmtId, f: Frame) {
        let Some(body) = self.body.clone() else {
            return;
        };
        let Some(stmt) = body.stmts.get(id.0 as usize) else {
            return;
        };
        let Arena::Body(body_id) = self.arena else {
            return;
        };
        let unit = Arena::Unit(body_id.unit());
        match &stmt.kind {
            StmtKind::Wait { on, until, timeout } => {
                for &e in on.iter().chain(until).chain(timeout) {
                    self.value(e, f);
                }
            }
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                for &e in std::iter::once(condition).chain(report).chain(severity) {
                    self.value(e, f);
                }
            }
            StmtKind::Report { message, severity } => {
                for &e in std::iter::once(message).chain(severity) {
                    self.value(e, f);
                }
            }
            StmtKind::SignalAssign {
                target,
                delay,
                value,
                ..
            } => {
                self.expr(*target, f);
                if let Some(crate::hir::Delay::Inertial { reject: Some(r) }) = delay {
                    self.expr(*r, f);
                }
                self.waveforms(value, f);
            }
            StmtKind::Force { target, value, .. } | StmtKind::VariableAssign { target, value } => {
                self.expr(*target, f);
                self.values(value, f);
            }
            StmtKind::Release { target, .. } => self.expr(*target, f),
            StmtKind::Call(e) => {
                let callee = match self.exprs.expr(*e) {
                    Expr::Apply { prefix, .. } => *prefix,
                    _ => *e,
                };
                self.name_at(*e, f, callee, Want::Procedure);
            }
            StmtKind::InstanceOrCall(e) => {
                let callee = match self.exprs.expr(*e) {
                    Expr::Apply { prefix, .. } => *prefix,
                    _ => *e,
                };
                self.name_at(*e, f, callee, Want::ComponentOrProcedure);
            }
            StmtKind::If { branches } => {
                for (c, b) in branches {
                    if let Some(c) = c {
                        self.value(*c, f);
                    }
                    self.statements(b, f);
                }
            }
            StmtKind::Case {
                selector,
                alternatives,
                ..
            } => {
                self.expr(*selector, f);
                for (choices, b) in alternatives {
                    self.choices(choices, f, false);
                    self.statements(b, f);
                }
            }
            StmtKind::Loop { scheme, body } => {
                let inner = match scheme {
                    Scheme::While(c) => {
                        self.value(*c, f);
                        f
                    }
                    Scheme::For { region, .. } => Frame::new(self.arena, *region, Pos::END),
                    Scheme::Forever => f,
                };
                self.loops.push(id);
                self.statements(body, inner);
                self.loops.pop();
            }
            StmtKind::Next { label, condition } | StmtKind::Exit { label, condition } => {
                if label.is_none() && self.loops.is_empty() {
                    let word = if matches!(stmt.kind, StmtKind::Exit { .. }) {
                        "an exit"
                    } else {
                        "a next"
                    };
                    self.issue(
                        code::WRONG_KIND,
                        Site::Label(body_id, id),
                        format!("{word} statement must be inside a loop"),
                    );
                }
                if let Some(label) = label {
                    let v = self.resolve_name(f, label);
                    let site = Site::Label(body_id, id);
                    self.simple(site.clone(), label, &v, Want::Label);
                    // The label must denote an enclosing loop (LRM 10.11).
                    // A loop of another body, such as the process around a
                    // subprogram, never encloses the statement.
                    let outside = match v.candidates().as_slice() {
                        [def @ Def::Decl(k)]
                            if matches!(
                                self.kind_of(def),
                                Some(DeclKind::Label(LabelClass::Loop))
                            ) =>
                        {
                            k.arena != self.arena
                                || decl_of(self.db, k).is_some_and(|(it, d)| {
                                    matches!(it.tree().decl(d).src, Src::Stmt(s) if !self.loops.contains(&s))
                                })
                        }
                        _ => false,
                    };
                    if outside {
                        self.issue(
                            code::WRONG_KIND,
                            site,
                            format!("{label} denotes a loop that does not enclose this statement"),
                        );
                    }
                }
                if let Some(c) = condition {
                    self.expr(*c, f);
                }
            }
            StmtKind::Return(e) => {
                if let Some(e) = e {
                    self.value(*e, f);
                }
            }
            StmtKind::Null | StmtKind::Psl | StmtKind::Process { .. } => {}
            StmtKind::Block {
                region,
                guard,
                generic_map,
                port_map,
                body,
            } => {
                let inner = Frame::new(unit, *region, Pos::END);
                // It stands before what the block declares, which is visible
                // only after its declaration (LRM 11.2, 12.3).
                if let Some(g) = guard {
                    self.expr(*g, f);
                }
                for (map, list) in [(generic_map, ListKind::Generic), (port_map, ListKind::Port)] {
                    if let Some(map) = map {
                        let formals = Formals::Known(
                            interface_of(self.db, unit, *region, list),
                            "the block".to_owned(),
                        );
                        if map.iter().any(|a| self.is_part(a.formal)) {
                            let other = match list {
                                ListKind::Generic => ListKind::Port,
                                _ => ListKind::Generic,
                            };
                            self.header = interface_of(self.db, unit, *region, other);
                        }
                        self.assocs(map, f, &formals);
                        self.header.clear();
                    }
                }
                self.statements(body, inner);
            }
            StmtKind::Instance {
                unit: what,
                generic_map,
                port_map,
            } => {
                let target = match what {
                    InstantiatedUnit::Component { name, .. } => self.component(*name, f),
                    InstantiatedUnit::Entity { name, architecture } => {
                        let d = self.name(*name, f, Want::Unit);
                        if let (Some(arch), Den::Defs(defs)) = (architecture, &d) {
                            self.architecture(*name, defs, arch);
                        }
                        d
                    }
                    InstantiatedUnit::Configuration(name) => self.name(*name, f, Want::Unit),
                };
                for (map, list) in [(generic_map, ListKind::Generic), (port_map, ListKind::Port)] {
                    if let Some(map) = map {
                        let formals = match &target {
                            Den::Defs(defs) => self.formals_of(defs, list),
                            _ => Formals::Unknown,
                        };
                        self.assocs(map, f, &formals);
                    }
                }
            }
            StmtKind::ForGenerate { region, body, .. } => {
                self.statements(body, Frame::new(unit, *region, Pos::END));
            }
            StmtKind::IfGenerate { alternatives } => {
                for (c, region, b) in alternatives {
                    if let Some(c) = c {
                        self.expr(*c, f);
                    }
                    self.statements(b, Frame::new(unit, *region, Pos::END));
                }
            }
            StmtKind::CaseGenerate {
                selector,
                alternatives,
            } => {
                self.expr(*selector, f);
                for (choices, region, b) in alternatives {
                    self.choices(choices, f, false);
                    self.statements(b, Frame::new(unit, *region, Pos::END));
                }
            }
        }
    }

    fn waveform(&mut self, w: &Waveform, f: Frame) {
        if let Waveform::Elements(list) = w {
            for (v, after) in list {
                self.value(*v, f);
                if let Some(a) = after {
                    self.expr(*a, f);
                }
            }
        }
    }

    fn waveforms(&mut self, w: &Waveforms, f: Frame) {
        match w {
            Waveforms::Simple(w) => self.waveform(w, f),
            Waveforms::Conditional(list) => {
                for (w, c) in list {
                    self.waveform(w, f);
                    if let Some(c) = c {
                        self.expr(*c, f);
                    }
                }
            }
            Waveforms::Selected {
                selector,
                alternatives,
                ..
            } => {
                self.expr(*selector, f);
                for (w, choices) in alternatives {
                    self.waveform(w, f);
                    self.choices(choices, f, false);
                }
            }
        }
    }

    fn values(&mut self, v: &Values, f: Frame) {
        match v {
            Values::Simple(e) => self.value(*e, f),
            Values::Conditional(list) => {
                for (e, c) in list {
                    self.value(*e, f);
                    if let Some(c) = c {
                        self.value(*c, f);
                    }
                }
            }
            Values::Selected {
                selector,
                alternatives,
                ..
            } => {
                self.expr(*selector, f);
                for (e, choices) in alternatives {
                    self.expr(*e, f);
                    self.choices(choices, f, false);
                }
            }
        }
    }

    fn choices(&mut self, choices: &[Choice], f: Frame, aggregate: bool) {
        for c in choices {
            if let Choice::Expr(e) = c {
                if aggregate && let Expr::Name(n) = self.exprs.expr(*e) {
                    // A record element or an index value: only the
                    // aggregate's type tells, so typing resolves it.
                    let n = n.clone();
                    self.record(self.expr_site(*e), &n, Res::Deferred(Defer::Choice));
                } else {
                    self.expr(*e, f);
                }
            }
        }
    }

    // Expressions.

    fn type_mark(&mut self, e: ExprId, f: Frame) {
        match self.exprs.expr(e).clone() {
            Expr::Subtype(si) => self.subtype(&si, f),
            Expr::Name(_) | Expr::Selected { .. } => {
                self.name(e, f, Want::Type);
            }
            _ => self.expr(e, f),
        }
    }

    fn subtype(&mut self, si: &SubtypeIndication, f: Frame) {
        if let Some(r) = &si.resolution {
            self.resolution(r, f);
        }
        match self.exprs.expr(si.mark) {
            Expr::Name(_) | Expr::Selected { .. } => {
                self.name(si.mark, f, Want::Type);
            }
            _ => self.expr(si.mark, f),
        }
        if let Some(c) = &si.constraint {
            self.constraint(c, f);
        }
    }

    fn resolution(&mut self, r: &Resolution, f: Frame) {
        match r {
            Resolution::Function(e) => {
                self.name(*e, f, Want::Function);
            }
            Resolution::Element(r) => self.resolution(r, f),
            Resolution::Record(list) => {
                for (_, r) in list {
                    self.resolution(r, f);
                }
            }
            Resolution::Missing => {}
        }
    }

    fn constraint(&mut self, c: &Constraint, f: Frame) {
        match c {
            Constraint::Range(e) => self.expr(*e, f),
            Constraint::Array { index, element } => {
                for &e in index.iter().flatten() {
                    self.expr(e, f);
                }
                if let Some(el) = element {
                    self.constraint(el, f);
                }
            }
            Constraint::Record(list) => {
                for (_, c) in list {
                    if let Some(c) = c {
                        self.constraint(c, f);
                    }
                }
            }
        }
    }

    fn expr(&mut self, e: ExprId, f: Frame) {
        let mut stack = vec![e];
        while let Some(e) = stack.pop() {
            match self.exprs.expr(e).clone() {
                Expr::Missing | Expr::Literal(_) if !self.is_char(e) => {}
                Expr::Literal(_)
                | Expr::Name(_)
                | Expr::Selected { .. }
                | Expr::Attribute { .. }
                | Expr::Apply { .. }
                | Expr::Qualified { .. }
                | Expr::External { .. } => {
                    self.name(e, f, Want::Value);
                }
                Expr::Physical { unit, .. } => {
                    self.name(unit, f, Want::Value);
                }
                Expr::Allocator(x) | Expr::Paren(x) => stack.push(x),
                Expr::Unary { operand, .. } => stack.push(operand),
                Expr::Binary { lhs, rhs, .. } => {
                    stack.push(rhs);
                    stack.push(lhs);
                }
                Expr::Range { left, right, .. } => {
                    stack.push(right);
                    stack.push(left);
                }
                Expr::Aggregate(elements) => {
                    for el in &elements {
                        if let Some(choices) = &el.choices {
                            self.choices(choices, f, true);
                        }
                        self.expr(el.value, f);
                    }
                }
                Expr::Subtype(si) => self.subtype(&si, f),
                Expr::Missing => {}
            }
        }
    }

    /// An expression whose operands must be values (LRM 9.1): names that
    /// denote types, packages, labels or procedures are reported.
    fn value(&mut self, e: ExprId, f: Frame) {
        let mut stack = vec![e];
        while let Some(e) = stack.pop() {
            match self.exprs.expr(e).clone() {
                Expr::Paren(x) => stack.push(x),
                Expr::Unary { operand, .. } => stack.push(operand),
                Expr::Binary { lhs, rhs, .. } => {
                    stack.push(rhs);
                    stack.push(lhs);
                }
                Expr::Name(_) | Expr::Selected { .. } => {
                    self.name(e, f, Want::Expression);
                }
                Expr::Apply { prefix, .. }
                    if matches!(
                        self.exprs.expr(prefix),
                        Expr::Name(_) | Expr::Selected { .. }
                    ) =>
                {
                    self.name_at(e, f, prefix, Want::Callee);
                }
                _ => self.expr(e, f),
            }
        }
    }

    fn is_char(&self, e: ExprId) -> bool {
        matches!(self.exprs.expr(e), Expr::Literal(Literal::Char(_)))
    }

    /// Resolve a name and report it. Prefix chains are folded from the
    /// innermost prefix outward without recursion.
    fn name(&mut self, e: ExprId, f: Frame, want: Want) -> Den {
        self.name_at(e, f, e, want)
    }

    /// Resolve a name whose link `target` must be of the kind `want`.
    fn name_at(&mut self, e: ExprId, f: Frame, target: ExprId, want: Want) -> Den {
        let mut chain = vec![e];
        let mut cur = e;
        while let Expr::Selected { prefix, .. }
        | Expr::Attribute { prefix, .. }
        | Expr::Apply { prefix, .. } = self.exprs.expr(cur)
        {
            cur = *prefix;
            chain.push(cur);
        }
        let mut den: Option<Den> = None;
        for &x in chain.iter().rev() {
            // The prefixes of a unit name are library and unit names the
            // index has checked.
            let w = if x == target || want == Want::Unit {
                want
            } else {
                Want::Value
            };
            den = Some(self.name_one(x, f, w, den));
        }
        den.unwrap_or(Den::Silent)
    }

    /// Resolve one link of a name, given what its prefix denotes.
    fn name_one(&mut self, e: ExprId, f: Frame, want: Want, prefix_den: Option<Den>) -> Den {
        let outer = self.here.replace(f);
        let den = self.name_one_here(e, f, want, prefix_den);
        self.here = outer;
        den
    }

    /// A simple name `n` at `f` in the block configuration of an external
    /// block, or in its configuration items, that the declarations visible
    /// there leave without any candidate, and that denotes declarations a
    /// block an enclosing block configuration configures makes visible. The
    /// text does not extend their scope or visibility into such a block
    /// configuration (LRM 3.4.2, 12.2, 12.3); the name keeps its
    /// denotation, and the place is the deviation DT0908.
    fn outer_block_name(&mut self, site: Site, f: Frame, n: &Name, den: &Den) {
        let Den::Defs(defs) = den else { return };
        if defs.is_empty() || f.scope.arena != self.arena {
            return;
        }
        if !matches!(self.arena, Arena::Unit(_))
            || !super::scope::external_region(self.items.tree(), f.scope.region)
        {
            return;
        }
        // Name resolution took the candidates the text gives, and the
        // fallback frames only for a name they leave without one
        // (lookup_at).
        if super::visible::lookup_at(self.db, self.project, f, n, None).2 {
            self.issue(
                crate::base::strict::OUTER_BLOCK_NAME,
                site,
                super::visible::outer_block_message(n),
            );
        }
    }

    /// The frames to select the suffix of the selected name `e` with: the
    /// ones that gave its root simple name its candidates ([`super::visible::lookup_at`]),
    /// as an expanded name selects through them from an enclosing
    /// construct (LRM 8.3).
    fn prefix_frames(&self, e: ExprId, f: Frame) -> Vec<Frame> {
        let mut cur = e;
        for _ in 0..256 {
            match self.exprs.expr(cur) {
                Expr::Selected { prefix, .. } => cur = *prefix,
                Expr::Name(n) => return super::visible::name_chain(self.db, self.project, f, n),
                _ => break,
            }
        }
        chain(self.db, self.project, f)
    }

    fn name_one_here(&mut self, e: ExprId, f: Frame, want: Want, prefix_den: Option<Den>) -> Den {
        let mut prefix_den = prefix_den;
        match self.exprs.expr(e).clone() {
            Expr::Name(n) => {
                let v = self.visible(f, &n);
                let den = self.simple(self.expr_site(e), &n, &v, want);
                self.outer_block_name(self.expr_site(e), f, &n, &den);
                den
            }
            Expr::Literal(lit @ Literal::Char(_)) => {
                let Some(n) = lit.designator() else {
                    return Den::Silent;
                };
                let v = self.resolve_name(f, &n);
                let den = self.simple(self.expr_site(e), &n, &v, Want::Value);
                self.outer_block_name(self.expr_site(e), f, &n, &den);
                den
            }
            Expr::Selected { suffix, all, .. } => {
                let p = prefix_den.take().unwrap_or(Den::Silent);
                let Some(s) = suffix.filter(|_| !all) else {
                    return match p {
                        Den::Silent => Den::Silent,
                        _ => Den::Value,
                    };
                };
                self.selected(e, p, &s, f, want)
            }
            Expr::Attribute {
                signature,
                designator,
                ..
            } => {
                let p = prefix_den.take().unwrap_or(Den::Silent);
                if let Some(sig) = &signature {
                    self.signature(sig, f);
                }
                if let Some(d) = designator {
                    self.attribute(e, &d, f, &p);
                }
                Den::Value
            }
            Expr::Apply { args, .. } => {
                let p = prefix_den.take().unwrap_or(Den::Silent);
                let formals = match &p {
                    Den::Silent => Formals::Unknown,
                    Den::Defs(defs) if args.iter().any(|a| self.is_part(a.formal)) => {
                        self.parameters_of(defs)
                    }
                    _ => Formals::Deferred,
                };
                self.assocs(&args, f, &formals);
                match p {
                    Den::Silent => Den::Silent,
                    _ => Den::Value,
                }
            }
            Expr::Qualified { mark, operand } => {
                self.type_mark(mark, f);
                self.expr(operand, f);
                Den::Value
            }
            Expr::External { path, subtype, .. } => {
                self.type_mark(subtype, f);
                self.external(e, &path, f);
                Den::Value
            }
            _ => {
                self.expr(e, f);
                Den::Value
            }
        }
    }

    fn visible(&self, f: Frame, n: &Name) -> Arc<Visible> {
        if !self.formals.is_empty() {
            let own = self.formals.iter().filter(|(x, _)| x == n);
            let direct: Vec<Def> = own.map(|(_, d)| d.clone()).collect();
            if !direct.is_empty() {
                return Arc::new(Visible {
                    direct,
                    ..Visible::default()
                });
            }
        }
        if let Some(o) = self.overlay {
            let t = table(self.db, o.scope.arena);
            let lookup = t
                .lookup
                .get(o.scope.region.0 as usize)
                .copied()
                .unwrap_or(o.scope.region);
            if let Some(list) = t.region(lookup).names.get(n) {
                let mut direct: Vec<Def> = list
                    .iter()
                    .filter_map(|i| item_def(self.db, o.scope.arena, i))
                    .collect();
                super::visible::dedup(&mut direct);
                if !direct.is_empty() {
                    return Arc::new(Visible {
                        direct,
                        ..Visible::default()
                    });
                }
            }
        }
        self.resolve_name(f, n)
    }

    fn simple(&mut self, site: Site, n: &Name, v: &Visible, want: Want) -> Den {
        let defs = if v.conflict {
            Vec::new()
        } else {
            v.candidates()
        };
        match defs.as_slice() {
            [] => {
                self.record(site.clone(), n, Res::Unresolved);
                let Some((code, message)) = undenoted(self.db, n, v) else {
                    return Den::Silent;
                };
                let (code, message) = match want {
                    Want::Component if code == code::UNDECLARED => (
                        code::MISSING_COMPONENT,
                        format!("no component {n} is visible"),
                    ),
                    Want::Label if code == code::UNDECLARED => (
                        code,
                        format!("no loop labelled {n} encloses this statement"),
                    ),
                    // The index reports the name.
                    Want::Unit if matches!(code, code::UNDECLARED | code::BEFORE_DECLARATION) => {
                        return Den::Silent;
                    }
                    _ => (code, message),
                };
                self.issue(code, site, message);
                Den::Silent
            }
            [one] => {
                self.check(&site, n, one, want);
                self.record(site, n, Res::Def(one.clone()));
                Den::Defs(defs)
            }
            _ => {
                if !matches!(want, Want::Value | Want::Unit | Want::Package)
                    && defs.iter().all(|d| !self.fits(d, want))
                {
                    self.check(&site, n, &defs[0], want);
                }
                self.record(site, n, Res::Overloaded(defs.clone().into()));
                Den::Defs(defs)
            }
        }
    }

    /// Resolve the name `e` of a component: what it denotes, through
    /// aliases (LRM 6.6.1, 7.3.1, 11.7.1). The use recorded is that of the
    /// alias.
    fn component(&mut self, e: ExprId, f: Frame) -> Den {
        match self.name(e, f, Want::Component) {
            Den::Defs(defs) => match defs.as_slice() {
                [one] => match denoted_component(self.db, self.project, one) {
                    Denoted::Component(k) => Den::Defs(vec![Def::Decl(k)]),
                    Denoted::Other => Den::Defs(defs),
                    Denoted::Unknown => Den::Silent,
                },
                _ => Den::Defs(defs),
            },
            den => den,
        }
    }

    /// Whether `def`, a declaration of kind `kind`, denotes a component,
    /// itself or through aliases; an alias whose own name is reported
    /// counts as one, so that its uses are not reported again.
    fn is_component(&self, def: &Def, kind: Option<&DeclKind>) -> bool {
        match kind {
            Some(DeclKind::Component) => true,
            Some(DeclKind::Alias { .. }) => {
                denoted_component(self.db, self.project, def) != Denoted::Other
            }
            _ => false,
        }
    }

    /// Report a definition of the wrong kind for its place.
    fn check(&mut self, site: &Site, n: &Name, def: &Def, want: Want) {
        let ok = self.fits(def, want);
        self.report_kind(site, n, def, want, ok);
    }

    /// Whether a definition is of the kind its place needs.
    fn fits(&self, def: &Def, want: Want) -> bool {
        let kind = self.kind_of(def);
        match want {
            Want::Type => is_type_mark(kind.as_ref()),
            Want::Component => self.is_component(def, kind.as_ref()),
            Want::Function => {
                matches!(def, Def::Implicit(_))
                    || matches!(
                        kind,
                        Some(
                            DeclKind::Subprogram { function: true, .. }
                                | DeclKind::InterfaceSubprogram { function: true, .. }
                                | DeclKind::Alias { .. }
                        )
                    )
            }
            Want::Unit | Want::Package => {
                matches!(def, Def::Unit(_) | Def::Library(_))
                    || matches!(
                        kind,
                        Some(
                            DeclKind::Package { .. }
                                | DeclKind::PackageInstance
                                | DeclKind::InterfacePackage { .. }
                                | DeclKind::Subprogram { .. }
                                | DeclKind::Alias { .. }
                        )
                    )
            }
            Want::Label => matches!(kind, Some(DeclKind::Label(crate::hir::LabelClass::Loop))),
            Want::Procedure => {
                matches!(def, Def::Implicit(_))
                    || matches!(def, Def::Decl(_))
                        && matches!(
                            kind,
                            None | Some(
                                DeclKind::Subprogram {
                                    function: false,
                                    ..
                                } | DeclKind::InterfaceSubprogram {
                                    function: false,
                                    ..
                                } | DeclKind::Alias { .. }
                            )
                        )
            }
            Want::ComponentOrProcedure => {
                self.is_component(def, kind.as_ref())
                    || !matches!(
                        kind,
                        Some(DeclKind::Alias {
                            signature: false,
                            ..
                        })
                    ) && self.fits(def, Want::Procedure)
            }
            Want::Expression | Want::Callee => {
                let not_value = match def {
                    Def::Library(_) | Def::Unit(_) | Def::Alternative(..) => true,
                    Def::Implicit(_) => false,
                    Def::Decl(_) => matches!(
                        kind,
                        Some(
                            DeclKind::Package { .. }
                                | DeclKind::PackageBody
                                | DeclKind::PackageInstance
                                | DeclKind::InterfacePackage { .. }
                                | DeclKind::Component
                                | DeclKind::Label(_)
                                | DeclKind::GroupTemplate { .. }
                                | DeclKind::Group
                                | DeclKind::Subprogram {
                                    function: false,
                                    ..
                                }
                                | DeclKind::InterfaceSubprogram {
                                    function: false,
                                    ..
                                }
                        )
                    ),
                };
                // A type mark may prefix a conversion, not stand alone.
                let bare_type = want == Want::Expression
                    && matches!(
                        kind,
                        Some(DeclKind::Type(_) | DeclKind::Subtype | DeclKind::InterfaceType)
                    );
                !not_value && !bare_type
            }
            _ => true,
        }
    }

    fn report_kind(&mut self, site: &Site, n: &Name, def: &Def, want: Want, ok: bool) {
        if !ok {
            let expected = match want {
                Want::Type => TYPE_MARK,
                Want::Component => "a component",
                Want::Unit | Want::Package => "a design unit",
                Want::Function => "a resolution function",
                Want::Procedure => "a procedure",
                Want::ComponentOrProcedure => "a component or a procedure",
                Want::Expression => "a value",
                Want::Callee => "a function, an object or a type",
                _ => "a loop label",
            };
            let (code, message) = wrong_kind(self.db, n, def, expected);
            self.issue(code, site.clone(), message);
        }
    }

    fn selected(&mut self, e: ExprId, p: Den, s: &Name, f: Frame, want: Want) -> Den {
        let site = self.expr_site(e);
        match p {
            Den::Silent => {
                self.record(site, s, Res::Unresolved);
                Den::Silent
            }
            Den::Value => {
                if want == Want::Type {
                    self.record(site.clone(), s, Res::Unresolved);
                    self.issue(code::WRONG_KIND, site, element_is_no_type(s, "a value"));
                    return Den::Silent;
                }
                self.record(site, s, Res::Deferred(Defer::Field));
                Den::Value
            }
            Den::Defs(defs) if self.outside_uninstantiated(&defs, f) => {
                self.record(site.clone(), s, Res::Unresolved);
                self.issue(
                    code::NOT_SELECTABLE,
                    site,
                    format!(
                        "{s} is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)"
                    ),
                );
                Den::Silent
            }
            Den::Defs(defs) => {
                let frames = self.prefix_frames(e, f);
                match select(self.db, self.project, &frames, &defs, s) {
                    Selected::Defs(found) => {
                        if found.len() == 1 {
                            self.check(&site, s, &found[0], want);
                            self.record(site, s, Res::Def(found[0].clone()));
                        } else {
                            if !matches!(want, Want::Value | Want::Unit | Want::Package)
                                && found.iter().all(|d| !self.fits(d, want))
                            {
                                self.check(&site, s, &found[0], want);
                            }
                            self.record(site, s, Res::Overloaded(found.clone().into()));
                        }
                        Den::Defs(found)
                    }
                    Selected::Deferred if want == Want::Type => {
                        self.record(site.clone(), s, Res::Unresolved);
                        // An alias in error is reported where it is declared.
                        let reported = matches!(defs.as_slice(), [Def::Decl(k)]
                            if matches!(super::visible::decl_kind(self.db, &defs[0]),
                                Some(DeclKind::Alias { signature: false, .. }))
                                && super::visible::alias_reported(self.db, self.project, k));
                        if !reported {
                            let prefix = match defs.as_slice() {
                                [def] => super::visible::what(self.db, def),
                                _ => "a call".to_owned(),
                            };
                            self.issue(code::WRONG_KIND, site, element_is_no_type(s, &prefix));
                        }
                        Den::Silent
                    }
                    Selected::Deferred => {
                        self.record(site, s, Res::Deferred(Defer::Field));
                        Den::Value
                    }
                    Selected::Missing(container) => {
                        self.record(site.clone(), s, Res::Unresolved);
                        let library = matches!(defs.as_slice(), [Def::Library(_)]);
                        // Nothing can be selected from a package instance in
                        // itself. Where it is named through its library,
                        // that is reported (DT0211).
                        let itself = matches!(defs.as_slice(), [Def::Unit(u)] if *u == self.arena.unit()
                                && super::data::unit_kind(self.db, *u)
                                    == Some(crate::index::UnitKind::PackageInstance))
                            && matches!(self.exprs.expr(e), Expr::Selected { prefix, .. }
                                if matches!(self.exprs.expr(*prefix), Expr::Selected { .. }));
                        if !(itself || library && want == Want::Unit) {
                            let code = if library {
                                crate::index::code::MISSING_UNIT
                            } else {
                                code::NOT_IN_CONTAINER
                            };
                            self.issue(code, site, format!("{s} is not declared in {container}"));
                        }
                        Den::Silent
                    }
                    Selected::NotSelectable(message) => {
                        self.record(site.clone(), s, Res::Unresolved);
                        self.issue(code::NOT_SELECTABLE, site, message);
                        Den::Silent
                    }
                    Selected::Silent => {
                        self.record(site, s, Res::Unresolved);
                        Den::Silent
                    }
                }
            }
        }
    }

    /// Whether `defs` is an uninstantiated package and the place `f` lies
    /// outside it: outside its declaration and its body (LRM 4.7). A
    /// library unit's package and body are design units of their own; a
    /// nested package encloses the place when a region around the place,
    /// in its design unit or its secondary units, lies within the package
    /// or within its body.
    fn outside_uninstantiated(&self, defs: &[Def], f: Frame) -> bool {
        let same_unit = |a: UnitSource, b: UnitSource| match (
            super::unit_id(self.db, a),
            super::unit_id(self.db, b),
        ) {
            (Some(x), Some(y)) => x.library == y.library && x.primary == y.primary,
            _ => true,
        };
        match defs {
            [Def::Unit(u)] if uninstantiated_unit(self.db, *u) => !same_unit(*u, self.arena.unit()),
            [Def::Decl(k)] if uninstantiated_decl(self.db, k) => {
                let base = k.uninstantiated();
                let unit = base.arena.unit();
                let depth = base.region.len();
                !super::scope::enclosing(self.db, f.scope)
                    .iter()
                    .any(|(arena, path)| {
                        same_unit(arena.unit(), unit)
                            && path.len() > depth
                            && path[..depth] == base.region[..]
                            && matches!(&path[depth], super::RegionSeg::Decl(n, _) if *n == base.name)
                    })
            }
            _ => false,
        }
    }

    fn attribute(&mut self, e: ExprId, d: &Name, f: Frame, prefix: &Den) {
        let quiet = matches!(prefix, Den::Silent);
        let site = self.expr_site(e);
        let v = self.resolve_name(f, d);
        let user: Vec<Def> = v
            .candidates()
            .into_iter()
            .filter(|c| matches!(self.kind_of(c), Some(DeclKind::Attribute)))
            .collect();
        if let Some(a) = user.first() {
            self.record(site.clone(), d, Res::Def(a.clone()));
            self.outer_block_name(site.clone(), f, d, &Den::Defs(vec![a.clone()]));
            if let Den::Defs(defs) = prefix
                && let [Def::Decl(k)] = defs.as_slice()
            {
                match self.decorated(k, d, f) {
                    Decorated::Yes => {}
                    Decorated::Later => self.issue(
                        code::BEFORE_DECLARATION,
                        site,
                        format!(
                            "{} is decorated with attribute {d} only after this use",
                            k.name
                        ),
                    ),
                    Decorated::No => self.issue(
                        code::UNDECLARED,
                        site,
                        format!("no attribute specification gives {} attribute {d}", k.name),
                    ),
                }
            }
        } else if PREDEFINED_ATTRIBUTES.contains(&d.as_str()) {
            self.record(site.clone(), d, Res::PredefinedAttribute);
            // 'RANGE and 'REVERSE_RANGE need an array prefix (LRM 16.2.3).
            if matches!(d.as_str(), "range" | "reverse_range")
                && let Den::Defs(defs) = prefix
                && let [def] = defs.as_slice()
                && super::visible::is_scalar_type(self.db, self.project, def)
            {
                self.issue(
                    code::WRONG_KIND,
                    site,
                    format!(
                        "the prefix of '{d} must be an array, not scalar {}",
                        what(self.db, def)
                    ),
                );
            }
        } else {
            self.record(site.clone(), d, Res::Unresolved);
            if !quiet {
                self.issue(
                    code::UNDECLARED,
                    site,
                    format!("no attribute {d} is visible"),
                );
            }
        }
    }

    /// Whether an attribute specification for attribute `a` of the named
    /// entity `k` precedes a use at `f`. It appears in the declarative part
    /// that declares the entity (LRM 7.2). Entities whose declarative part
    /// is in another arena, such as subprogram parameters, and aliases,
    /// whose attributes are those of the aliased name, count as decorated.
    fn decorated(&self, k: &super::DeclKey, a: &Name, f: Frame) -> Decorated {
        if k.instance.is_some() {
            return Decorated::Yes;
        }
        let Some((it, d)) = decl_of(self.db, k) else {
            return Decorated::Yes;
        };
        let tree = it.tree();
        if matches!(tree.decl(d).kind, DeclKind::Alias { .. }) {
            return Decorated::Yes;
        }
        let t = table(self.db, k.arena);
        let Some(&(mut region, _)) = t.at.get(d.0 as usize) else {
            return Decorated::Yes;
        };
        match &tree.region(region).owner {
            Owner::Interface(ListKind::Generic | ListKind::Port) => {
                match tree.region(region).parent {
                    Some(p) if p == ItemTree::ROOT => region = p,
                    _ => return Decorated::Yes,
                }
            }
            Owner::Interface(_) => return Decorated::Yes,
            Owner::Decl(o) if !matches!(tree.decl(*o).kind, DeclKind::Package { .. }) => {
                return Decorated::Yes;
            }
            _ => {}
        }
        // The earliest specification of `a` naming the entity, naming
        // `others` or `all`, or naming an alias that denotes the entity
        // (LRM 7.2). The last is looked up only when the first two find
        // none that decorates the use.
        let here = f.scope.arena == k.arena && f.scope.region == region;
        let mut found: Vec<Pos> = [Some(k.name.clone()), None]
            .into_iter()
            .filter_map(|entity| t.attribute_specs.get(&(region, a.clone(), entity)).copied())
            .collect();
        let mut lookups = 2;
        if !found.iter().any(|&p| !here || p < f.pos) {
            lookups += 1;
            let by_alias = alias_attribute_specs_query(self.db, self.project, k.arena);
            found.extend(by_alias.get(&(region, a.clone(), k.clone())).copied());
        }
        self.db.note_steps("attribute specification", found.len());
        self.db
            .note_steps("attribute specification lookup", lookups);
        let Some(first) = found.into_iter().min() else {
            let interface = matches!(
                tree.decl(d).kind,
                DeclKind::InterfaceObject {
                    list: ListKind::Generic | ListKind::Port,
                    ..
                }
            );
            return interface
                .then(|| self.architecture_spec(k, a, f))
                .flatten()
                .unwrap_or(Decorated::No);
        };
        if !here || first < f.pos {
            Decorated::Yes
        } else {
            Decorated::Later
        }
    }

    /// A specification of `a` for the port or generic `k` of an entity
    /// that stands in the declarative part of an architecture of that
    /// entity, seen from within the architecture. LRM 7.2 places it in the
    /// entity; it is accepted as a deviation (`DT0904`) and decorates the
    /// interface object for uses within that architecture.
    fn architecture_spec(&self, k: &super::DeclKey, a: &Name, f: Frame) -> Option<Decorated> {
        let own = f.scope.arena.unit();
        let (Some(arch), Some(entity)) = (
            super::unit_id(self.db, own),
            super::unit_id(self.db, k.arena.unit()),
        ) else {
            return None;
        };
        if !(arch.kind == UnitKind::Architecture
            && entity.kind == UnitKind::Entity
            && arch.library == entity.library
            && arch.primary == entity.primary)
        {
            return None;
        }
        let t = table(self.db, Arena::Unit(own));
        let pos = *t
            .attribute_specs
            .get(&(ItemTree::ROOT, a.clone(), Some(k.name.clone())))?;
        let here = f.scope.arena == Arena::Unit(own) && f.scope.region == ItemTree::ROOT;
        Some(if !here || pos < f.pos {
            Decorated::Yes
        } else {
            Decorated::Later
        })
    }

    fn external(&mut self, e: ExprId, path: &crate::hir::ExternalPath, f: Frame) {
        let names: Vec<Option<Name>> = path.segments.iter().map(|s| s.name.clone()).collect();
        for s in &path.segments {
            if let Some(i) = s.index {
                self.expr(i, f);
            }
        }
        if path.kind == crate::hir::PathKind::Package {
            // `@library.package.object`: the library and package resolve now.
            let mut defs: Option<Vec<Def>> = None;
            for (i, n) in names.iter().enumerate() {
                let site = Site::Path(self.arena, e, i as u32);
                let Some(n) = n else { return };
                if i == 0 {
                    let v = self.resolve_name(f, n);
                    match v.candidates().as_slice() {
                        [Def::Library(l)] => {
                            let lib = vec![Def::Library(l.clone())];
                            self.outer_block_name(site.clone(), f, n, &Den::Defs(lib.clone()));
                            self.record(site, n, Res::Def(Def::Library(l.clone())));
                            defs = Some(lib);
                        }
                        _ => {
                            self.record(site.clone(), n, Res::Unresolved);
                            self.issue(
                                code::UNDECLARED,
                                site,
                                format!("no library {n} is visible"),
                            );
                            return;
                        }
                    }
                    continue;
                }
                let Some(prefix) = defs.take() else { return };
                // The frames that resolved the library name (lookup_at).
                let frames = match &names[0] {
                    Some(first) => super::visible::name_chain(self.db, self.project, f, first),
                    None => chain(self.db, self.project, f),
                };
                match select(self.db, self.project, &frames, &prefix, n) {
                    Selected::Defs(found) => {
                        let res = match found.as_slice() {
                            [one] => Res::Def(one.clone()),
                            _ => Res::Overloaded(found.clone().into()),
                        };
                        self.record(site, n, res);
                        defs = Some(found);
                    }
                    Selected::Deferred => {
                        self.record(site, n, Res::Deferred(Defer::Field));
                    }
                    Selected::Missing(what) => {
                        self.record(site.clone(), n, Res::Unresolved);
                        self.issue(
                            code::NOT_IN_CONTAINER,
                            site,
                            format!("{n} is not declared in {what}"),
                        );
                        return;
                    }
                    Selected::NotSelectable(m) => {
                        self.record(site.clone(), n, Res::Unresolved);
                        self.issue(code::NOT_SELECTABLE, site, m);
                        return;
                    }
                    Selected::Silent => {
                        self.record(site, n, Res::Unresolved);
                        return;
                    }
                }
            }
            return;
        }
        for (i, n) in names.iter().enumerate() {
            if let Some(n) = n {
                self.record(
                    Site::Path(self.arena, e, i as u32),
                    n,
                    Res::Deferred(Defer::External),
                );
            }
        }
    }

    // Associations.

    fn assocs(&mut self, list: &[Assoc], f: Frame, formals: &Formals) {
        for (i, a) in list.iter().enumerate() {
            if let Some(formal) = a.formal {
                self.formal(formal, f, formals);
            }
            match a.actual {
                Actual::Expr(x) if self.of_generic_type(formals, i, a) => self.type_actual(x, f),
                Actual::Expr(x) | Actual::Inertial(x) => self.expr(x, f),
                _ => {}
            }
        }
    }

    /// Whether association `i` of a map, `a`, associates a generic type.
    fn of_generic_type(&self, formals: &Formals, i: usize, a: &Assoc) -> bool {
        let Formals::Known(list, _) = formals else {
            return false;
        };
        let def = match a.formal.map(|x| self.exprs.expr(x)) {
            None => list.get(i).map(|(_, d)| d),
            Some(Expr::Name(n)) => list.iter().find(|(x, _)| x == n).map(|(_, d)| d),
            Some(_) => None,
        };
        def.is_some_and(|d| self.kind_of(d) == Some(DeclKind::InterfaceType))
    }

    /// The actual of a generic type, a subtype indication (LRM 6.5.7.2).
    /// Written as a name with parenthesised groups, each group is read as
    /// the declaration grammar reads a constraint: the element names of a
    /// record constraint are resolved with the record's type, by typing.
    fn type_actual(&mut self, x: ExprId, f: Frame) {
        let exprs = self.exprs.clone();
        let src = |e: ExprId| exprs.expr(e).clone();
        let Some((mark, groups)) = crate::hir::apply_groups(&src, x) else {
            return self.expr(x, f);
        };
        if groups.is_empty() {
            return self.expr(x, f);
        }
        self.name(mark, f, Want::Value);
        let mut work: Vec<(Vec<Vec<Assoc>>, u32)> = vec![(groups, 0)];
        while let Some((groups, depth)) = work.pop() {
            if depth > 64 {
                break;
            }
            for g in &groups {
                // Typing reports a record constraint that is not the last group
                // (DT0309), so its element names are left to it there too.
                if crate::hir::is_record_group(&src, g) {
                    for a in g {
                        let Actual::Expr(e) = a.actual else { continue };
                        match crate::hir::record_element(&src, e) {
                            Some((n, inner)) => {
                                if let Expr::Name(name) = exprs.expr(n) {
                                    let site = self.expr_site(n);
                                    self.record(site, name, Res::Deferred(Defer::Field));
                                }
                                work.push((inner, depth + 1));
                            }
                            None => self.expr(e, f),
                        }
                    }
                } else {
                    for a in g {
                        if let Actual::Expr(e) = a.actual {
                            self.expr(e, f);
                        }
                    }
                }
            }
        }
    }

    fn formal_name(&mut self, e: ExprId, n: &Name, formals: &Formals) {
        let site = self.expr_site(e);
        match formals {
            Formals::Deferred | Formals::Call(_) => self.record(site, n, Res::Formal(None)),
            Formals::Unknown => self.record(site, n, Res::Unresolved),
            Formals::Known(list, owner) => {
                let found: Vec<&Def> = list
                    .iter()
                    .filter(|(x, _)| x == n)
                    .map(|(_, d)| d)
                    .collect();
                match found.as_slice() {
                    [] => {
                        self.record(site.clone(), n, Res::Unresolved);
                        self.issue(
                            code::NO_SUCH_FORMAL,
                            site,
                            format!("{n} is not a formal of {owner}"),
                        );
                    }
                    [one, ..] => self.record(site, n, Res::Formal(Some((*one).clone()))),
                }
            }
        }
    }

    fn formal(&mut self, e: ExprId, f: Frame, formals: &Formals) {
        // The names whose prefixes are formals or parts of one, innermost
        // last. What each records comes after what its prefix does.
        let mut parts = Vec::new();
        let mut x = e;
        // Whether an indexed name or slice of a part of the name at the
        // root of `e` is one of a formal: the same for each.
        let mut member = None;
        let mut root = None;
        loop {
            match self.exprs.expr(x).clone() {
                Expr::Name(n) => {
                    self.formal_name(x, &n, formals);
                    root = Some(n);
                    break;
                }
                Expr::Selected { prefix, .. } => {
                    parts.push(x);
                    x = prefix;
                }
                Expr::Apply { prefix, args } => {
                    let simple = !matches!(
                        self.exprs.expr(prefix),
                        Expr::Selected { .. } | Expr::Apply { .. }
                    );
                    let is_formal = match member {
                        Some(m) if !simple => m,
                        _ => self.applies_formal(prefix, simple, f, formals),
                    };
                    if !simple {
                        member = Some(is_formal);
                    }
                    if is_formal {
                        parts.push(x);
                        x = prefix;
                        continue;
                    }
                    // A conversion function or type mark applied to the formal.
                    self.name(prefix, f, Want::Value);
                    for a in &args {
                        if let Some(parameter) = a.formal {
                            self.formal(parameter, f, &Formals::Deferred);
                        }
                        match a.actual {
                            Actual::Expr(x) | Actual::Inertial(x) => self.formal(x, f, formals),
                            _ => {}
                        }
                    }
                    break;
                }
                _ => {
                    self.expr(x, f);
                    break;
                }
            }
        }
        while let Some(x) = parts.pop() {
            match self.exprs.expr(x).clone() {
                Expr::Selected { suffix, all, .. } => {
                    if let Some(s) = suffix.filter(|_| !all) {
                        self.record(self.expr_site(x), &s, Res::Deferred(Defer::Field));
                    }
                }
                Expr::Apply { args, .. } => {
                    let inner = self.hiding(root.as_ref(), formals);
                    let outer = std::mem::replace(&mut self.formals, inner);
                    // Locals are visible in the actual part alone (LRM 12.3 k,
                    // l).
                    let overlay = self.overlay.take();
                    self.assocs(&args, f, &Formals::Deferred);
                    self.formals = outer;
                    self.overlay = overlay;
                }
                _ => {}
            }
        }
    }

    /// Whether a name that applies `prefix`, a simple name when `simple`,
    /// is an indexed name or slice of a formal or of a part of one, rather
    /// than a conversion of a formal.
    fn applies_formal(
        &mut self,
        prefix: ExprId,
        simple: bool,
        f: Frame,
        formals: &Formals,
    ) -> bool {
        // The simple name at the root of the prefix.
        let mut root = prefix;
        while let Expr::Selected { prefix: p, .. } | Expr::Apply { prefix: p, .. } =
            self.exprs.expr(root)
        {
            root = *p;
        }
        let prefix_name = match self.exprs.expr(root) {
            Expr::Name(n) => Some(n.clone()),
            _ => None,
        };
        prefix_name.as_ref().is_some_and(|n| match formals {
            Formals::Known(list, _) => list.iter().any(|(x, _)| x == n),
            // The parameter is visible by selection in the formal part and
            // hides every other declaration of the name (LRM 12.3 j).
            Formals::Call(all) if all.iter().flatten().any(|(x, _)| x == n) => true,
            // A member of a formal, as `o.v(1)`, unless its root
            // names what an expanded name of a conversion function
            // is written through: a library, a design unit, a
            // package, a package instance or a label (LRM 8.3).
            Formals::Deferred | Formals::Call(_) | Formals::Unknown if !simple => {
                let v = self.resolve_name(f, n);
                !v.candidates().iter().any(|d| {
                    matches!(d, Def::Library(_) | Def::Unit(_))
                        || matches!(
                            self.kind_of(d),
                            Some(
                                DeclKind::Package { .. }
                                    | DeclKind::PackageInstance
                                    | DeclKind::InterfacePackage { .. }
                                    | DeclKind::Label(_)
                            )
                        )
                })
            }
            Formals::Deferred | Formals::Call(_) | Formals::Unknown => {
                // A conversion names a visible function or type;
                // anything else is an indexed or sliced formal.
                let v = self.resolve_name(f, n);
                !v.candidates().iter().any(|d| {
                    matches!(
                        self.kind_of(d),
                        Some(
                            DeclKind::Subprogram { .. }
                                | DeclKind::InterfaceSubprogram { .. }
                                | DeclKind::Type(_)
                                | DeclKind::Subtype
                                | DeclKind::Alias { .. }
                        )
                    ) || matches!(d, Def::Implicit(_))
                })
            }
        })
    }

    /// Whether the formal part `f` is more than the name of a formal.
    fn is_part(&self, f: Option<ExprId>) -> bool {
        f.is_some_and(|f| !matches!(self.exprs.expr(f), Expr::Name(_)))
    }

    /// The parameters of each of the subprograms `defs` that a call names.
    fn parameters_of(&self, defs: &[Def]) -> Formals {
        let mut all = Vec::new();
        for d in defs {
            let d = std::slice::from_ref(d);
            if let Formals::Known(list, _) = self.formals_of(d, ListKind::Parameter) {
                all.push(list);
            }
        }
        Formals::Call(all)
    }

    /// The formals visible by selection in a formal part whose formal is
    /// `root` (LRM 12.3 j to q): those of the interface list, or, in a call
    /// that can be of several subprograms, those that every one with a
    /// parameter `root` has a parameter of the name of.
    fn hiding(&self, root: Option<&Name>, formals: &Formals) -> Vec<(Name, Def)> {
        let has = |l: &[(Name, Def)], n: &Name| l.iter().any(|(x, _)| x == n);
        let mut out = match formals {
            Formals::Known(list, _) => [list.as_slice(), &self.header].concat(),
            Formals::Deferred | Formals::Unknown => Vec::new(),
            Formals::Call(all) => {
                let lists = || all.iter().filter(|l| root.is_some_and(|r| has(l, r)));
                let shared = |(n, _): &&(Name, Def)| lists().all(|l| has(l, n));
                lists().flatten().filter(shared).cloned().collect()
            }
        };
        // Within an index of a formal part of another list.
        let outer = self.formals.iter().filter(|(n, _)| !has(&out, n));
        let outer: Vec<_> = outer.cloned().collect();
        out.extend(outer);
        out
    }

    /// The generic or port list of an instantiated unit, component,
    /// package or subprogram.
    fn formals_of(&self, defs: &[Def], list: ListKind) -> Formals {
        let mut through;
        let mut defs = defs;
        if defs.iter().any(|d| self.names_subprogram(d)) {
            through = defs.iter().map(|d| self.unaliased(d)).collect::<Vec<_>>();
            // One subprogram named by an alias and by itself is one.
            let mut met: FastSet<Def> = FastSet::default();
            through.retain(|d| met.insert(d.clone()));
            defs = &through;
        }
        let [def] = defs else {
            return Formals::Unknown;
        };
        // An alias of a package denotes the package (LRM 6.6.3).
        let aliased = match self.kind_of(def) {
            Some(DeclKind::Alias { .. }) => container_of(self.db, self.project, def),
            _ => None,
        };
        let aliased = aliased.map(Def::from);
        let def = aliased.as_ref().unwrap_or(def);
        let what = what(self.db, def);
        match def {
            Def::Unit(u) => match unit_kind(self.db, *u) {
                // A package has no ports, and one without generics no
                // generic map: such a map names the wrong kind of unit,
                // which is reported where the unit is named.
                Some(UnitKind::Package) => {
                    let formals = interface_of(self.db, Arena::Unit(*u), ItemTree::ROOT, list);
                    if list == ListKind::Port || formals.is_empty() {
                        Formals::Unknown
                    } else {
                        Formals::Known(formals, what)
                    }
                }
                Some(UnitKind::Entity) => Formals::Known(
                    interface_of(self.db, Arena::Unit(*u), ItemTree::ROOT, list),
                    what,
                ),
                Some(UnitKind::Configuration) => {
                    let Some(id) = context_of(self.db, self.project, *u).target.clone() else {
                        return Formals::Unknown;
                    };
                    match lookup_unit(
                        self.db,
                        self.project,
                        id.library,
                        Expect::Entity,
                        id.primary,
                        None,
                    ) {
                        UnitLookup::Found(_, e) => Formals::Known(
                            interface_of(self.db, Arena::Unit(e), ItemTree::ROOT, list),
                            what,
                        ),
                        _ => Formals::Unknown,
                    }
                }
                _ => Formals::Unknown,
            },
            Def::Decl(k) => {
                let Some((it, d)) = decl_of(self.db, k) else {
                    return Formals::Unknown;
                };
                let decl = it.tree().decl(d);
                match (&decl.kind, decl.region) {
                    (
                        DeclKind::Component
                        | DeclKind::Package { .. }
                        | DeclKind::Subprogram { .. },
                        Some(r),
                    ) => Formals::Known(interface_of(self.db, k.arena, r, list), what),
                    _ => Formals::Unknown,
                }
            }
            _ => Formals::Unknown,
        }
    }

    /// Whether `def` is an alias with a signature.
    fn names_subprogram(&self, def: &Def) -> bool {
        matches!(
            self.kind_of(def),
            Some(DeclKind::Alias {
                signature: true,
                ..
            })
        )
    }

    /// The subprogram that an alias with a signature denotes, through other
    /// aliases or not, where no overload resolution is needed to tell which
    /// (LRM 6.6.3); any other definition itself.
    fn unaliased(&self, def: &Def) -> Def {
        let mut seen: FastSet<super::DeclKey> = FastSet::default();
        let mut at = def.clone();
        while let Def::Decl(k) = &at
            && self.names_subprogram(&at)
            && seen.insert(k.clone())
            && let Some(t) = alias_target(self.db, self.project, k)
        {
            at = seen_with(self.db, self.project, t, k);
        }
        at
    }
}

/// The ordinal of the generic list entry of `region`, the place of a
/// package header's generic map.
pub(crate) fn generic_list_ordinal(tree: &ItemTree, region: RegionId) -> Option<u32> {
    tree.regions
        .get(region.0 as usize)?
        .entries
        .iter()
        .find(|e| {
            matches!(e.kind, EntryKind::Interface(l)
                if tree.region(l).owner == Owner::Interface(ListKind::Generic))
        })
        .map(|e| e.ordinal)
}

/// The interface elements of the `list` interface list of a region.
pub(super) fn interface_of(
    db: &dyn Db,
    arena: Arena,
    region: RegionId,
    list: ListKind,
) -> Vec<(Name, Def)> {
    let it = items(db, arena);
    let tree = it.tree();
    let t = table(db, arena);
    let Some(r) = tree.regions.get(region.0 as usize) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in &r.entries {
        let EntryKind::Interface(l) = e.kind else {
            continue;
        };
        if tree.region(l).owner != Owner::Interface(list) {
            continue;
        }
        for x in &tree.region(l).entries {
            if let EntryKind::Decl(d) = x.kind
                && let (Some(n), Some(k)) = (tree.decl(d).name.clone(), t.key(d))
            {
                out.push((n, Def::Decl(k.clone())));
            }
        }
    }
    out
}

/// The kind of the interface list of an interface object that no declaration
/// of the list may name: a port or parameter list, and not a generic list
/// (LRM 6.5.6.1).
fn own_names_barred(kind: &DeclKind) -> Option<ListKind> {
    match kind {
        DeclKind::InterfaceObject {
            list: list @ (ListKind::Port | ListKind::Parameter),
            ..
        } => Some(*list),
        _ => None,
    }
}

/// The code and message for a simple name at `place`, a choice of an array
/// aggregate that typing resolved to the declaration `k`, if `place` is in a
/// declaration of the port or parameter list that declares `k`.
pub(crate) fn own_list_issue(
    db: &dyn Db,
    k: &super::DeclKey,
    place: (ScopeId, Pos),
    name: &Name,
) -> Option<(&'static str, String)> {
    let (scope, pos) = place;
    if k.instance.is_some() || k.arena != scope.arena {
        return None;
    }
    let t = table(db, k.arena);
    let d = t.find(k)?;
    let list = own_names_barred(&items(db, k.arena).tree().decl(d).kind)?;
    // The entries of one list share the position of the list.
    let (region, at) = t.at[d.0 as usize];
    let inside = region == scope.region && at.entry() == pos.entry() && pos.in_list();
    inside.then(|| (code::OWN_LIST, own_list_message(name, list)))
}

fn own_list_message(name: &Name, list: ListKind) -> String {
    let what = if list == ListKind::Port {
        "port"
    } else {
        "parameter"
    };
    format!(
        "{what} {name} is named in a declaration of its own {what} list, which only a generic list \
         allows (LRM 6.5.6.1)"
    )
}

/// Whether two declarations of one name in one declarative region are
/// homographs that may not coexist.
fn clashes(earlier: &DeclKind, later: &DeclKind) -> bool {
    if overloadable(earlier) && overloadable(later) {
        return false;
    }
    // A full type declaration completes an incomplete one.
    if matches!(earlier, DeclKind::Type(TypeKind::Incomplete)) && matches!(later, DeclKind::Type(_))
    {
        return false;
    }
    true
}

/// Whether `later` in a package body completes `earlier` of the package: a
/// deferred constant's full declaration.
fn completes(earlier: &DeclKind, later: &DeclKind) -> bool {
    matches!(
        (earlier, later),
        (
            DeclKind::Constant { deferred: true },
            DeclKind::Constant { deferred: false }
        )
    ) || matches!(earlier, DeclKind::Type(TypeKind::Incomplete))
}

fn is_package(k: &DeclKind) -> bool {
    matches!(k, DeclKind::Package { .. })
}

fn is_protected(k: &DeclKind) -> bool {
    matches!(k, DeclKind::Type(TypeKind::Protected))
}

/// The declaration named `name` of a kind `spec` accepts in `region`.
fn find_named(
    tree: &ItemTree,
    region: RegionId,
    name: &Name,
    spec: fn(&DeclKind) -> bool,
) -> Option<DeclId> {
    tree.region(region)
        .entries
        .iter()
        .find_map(|e| match e.kind {
            EntryKind::Decl(d)
                if tree.decl(d).name.as_ref() == Some(name) && spec(&tree.decl(d).kind) =>
            {
                Some(d)
            }
            _ => None,
        })
}

/// The type marks of a subprogram's parameters and result as written, by
/// their final segment: enough to pair a body with its declaration among
/// overloads, as the type stage would by profile.
fn shape(tree: &ItemTree, d: DeclId) -> (Vec<Option<Name>>, Option<Name>) {
    let last = |m: &Option<crate::hir::Mark>| -> Option<Name> {
        match m.as_ref()?.path.as_ref()?.last()? {
            crate::hir::Seg::Name(n) => Some(n.clone()),
            crate::hir::Seg::All => None,
        }
    };
    let params = tree
        .parameters(d)
        .into_iter()
        .map(|p| last(&tree.decl(p).mark))
        .collect();
    (params, last(&tree.decl(d).mark))
}

/// Whether a type declaration with this definition names a subtype of an
/// anonymous type.
fn names_subtype(kind: TypeKind) -> bool {
    matches!(
        kind,
        TypeKind::Range | TypeKind::Physical | TypeKind::Array { constrained: true }
    )
}

enum Decorated {
    Yes,
    Later,
    No,
}

fn class_word(c: crate::hir::EntityClass) -> &'static str {
    use crate::hir::EntityClass as C;
    match c {
        C::Entity => "entity",
        C::Architecture => "architecture",
        C::Configuration => "configuration",
        C::Procedure => "procedure",
        C::Function => "function",
        C::Package => "package",
        C::Type => "type",
        C::Subtype => "subtype",
        C::Constant => "constant",
        C::Signal => "signal",
        C::Variable => "variable",
        C::Component => "component",
        C::Label => "label",
        C::Literal => "literal",
        C::Units => "units",
        C::Group => "group",
        C::File => "file",
        C::Property => "property",
        C::Sequence => "sequence",
    }
}

/// The message for a type mark that selects `suffix` from the value or the
/// call that `prefix` describes: such a name denotes an element of a record or
/// of what an access value designates (LRM 8.3), never a type.
fn element_is_no_type(suffix: &Name, prefix: &str) -> String {
    format!("{suffix} is selected from {prefix}, so the name denotes no type or subtype (LRM 8.3)")
}

/// Whether two specifications are the same sequence of lexical elements
/// once the reserved word `pure` is left out of both.
fn same_but_pure(a: &[String], b: &[String]) -> bool {
    let plain = |t: &[String]| {
        t.iter()
            .filter(|s| *s != "pure")
            .cloned()
            .collect::<Vec<_>>()
    };
    a == b || plain(a) == plain(b)
}

/// Whether the specification of the subprogram `body` conforms to `spec`
/// (LRM 4.10), apart from the reserved word `pure`.
pub(super) fn conforming(db: &dyn Db, body: &super::DeclKey, spec: &super::DeclKey) -> bool {
    let (ours, theirs) = (spec_tokens(db, body), spec_tokens(db, spec));
    match (&ours, &theirs) {
        (Some(a), Some(b)) => same_but_pure(a, b),
        _ => ours == theirs,
    }
}

/// The specification tokens the HIR records for a declaration.
fn spec_tokens(db: &dyn Db, key: &super::DeclKey) -> Option<Arc<[String]>> {
    let (items, d) = super::visible::decl_of(db, key)?;
    let crate::hir::Src::Ast(ast) = items.tree().decl(d).src else {
        return None;
    };
    crate::hir::spec_tokens_query(db, key.arena.unit().file, ast)
}

/// The attribute specifications of each region of an arena that name an
/// object through an alias, by attribute and by the object the alias
/// denotes, through any number of aliases: the earliest position among
/// them (LRM 6.6, 7.2). Each entity designator is resolved once, so that
/// reading an attribute looks its specifications up instead of resolving
/// the designators of the region again. Only aliases without a signature
/// can denote an object, and a designator that is the object's own simple
/// name is left to the name table's index.
#[salsa::tracked(returns(clone))]
pub fn alias_attribute_specs_query(
    db: &dyn Db,
    project: Project,
    arena: Arena,
) -> Arc<FastMap<(RegionId, Name, super::DeclKey), Pos>> {
    db.note_execution("alias_attribute_specs");
    let items = items(db, arena);
    let tree = items.tree();
    let t = table(db, arena);
    let mut specs: FastMap<(RegionId, Name, super::DeclKey), Pos> = FastMap::default();
    for (r, region) in tree.regions.iter().enumerate() {
        for e in &region.entries {
            let EntryKind::Decl(s) = e.kind else { continue };
            let sd = tree.decl(s);
            let DeclKind::AttributeSpec {
                entities: Entities::List(list),
                ..
            } = &sd.kind
            else {
                continue;
            };
            let Some(a) = &sd.name else { continue };
            let Some((at, pos)) = t.at.get(s.0 as usize).copied() else {
                continue;
            };
            for n in list.iter().filter_map(|(n, _)| n.as_ref()) {
                db.note_steps("alias designator", 1);
                for k in alias_objects(db, project, n, Frame::new(arena, at, pos)) {
                    if k.name == *n {
                        continue;
                    }
                    specs
                        .entry((RegionId(r as u32), a.clone(), k))
                        .and_modify(|p| *p = (*p).min(pos))
                        .or_insert(pos);
                }
            }
        }
    }
    Arc::new(specs)
}

/// The declarations that the entity designator `n`, read at `f`, denotes
/// through an alias without a signature, following aliases of aliases.
fn alias_objects(db: &dyn Db, project: Project, n: &Name, f: Frame) -> Vec<super::DeclKey> {
    let mut out = Vec::new();
    for mut def in resolve_name(db, project, f, n).candidates() {
        // No bound on the length of the chain; a cycle stops it.
        let mut seen: FastSet<super::DeclKey> = FastSet::default();
        loop {
            if !matches!(
                decl_kind(db, &def),
                Some(DeclKind::Alias {
                    signature: false,
                    ..
                })
            ) {
                break;
            }
            let Def::Decl(a) = &def else { break };
            if !seen.insert(a.clone()) {
                break;
            }
            match super::visible::alias_target(db, project, a) {
                Some(next) => {
                    if let Def::Decl(t) = &next {
                        out.push(t.clone());
                    }
                    def = next;
                }
                None => break,
            }
        }
    }
    out
}
