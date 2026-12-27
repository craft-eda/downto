//! The project-wide typing result: per unit, every typed declaration in
//! words with the predefined operations of each type, all diagnostics and
//! counts.
use super::arena::{ArenaTypes, At, arena_types};
use super::hiding::{Entry, Hidden, overloads_at};
use super::implicit::implicit_ops;
use super::model::*;
use crate::base::{Diagnostic, FastMap, Name, Span};
use crate::db::{Db, Origin, Project};
use crate::hir::{
    self, BodyId, Constraint, DeclData, DeclExprs, DeclId, Expr, ExprId, ItemTree, SourceMap,
    TypeDef as HirTypeDef,
};
use crate::index::{UnitId, UnitKind, UnitSource, file_units};
use crate::resolve::{self, Arena, DeclKey, Def, Pos, ScopeId};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Counts of a typing report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeMetrics {
    /// Type declarations other than incomplete ones, and interface types.
    pub types: usize,
    pub subtypes: usize,
    /// Predefined operations the declared types implicitly declare.
    pub implicit_ops: usize,
    /// Declarations that can have a type: every one but labels, packages,
    /// components, specifications and the like.
    pub declarations: usize,
    pub typed: usize,
    /// Declarations left untyped, by reason.
    pub untyped: BTreeMap<&'static str, usize>,
}

impl TypeMetrics {
    pub fn add(&mut self, other: &Self) {
        self.types += other.types;
        self.subtypes += other.subtypes;
        self.implicit_ops += other.implicit_ops;
        self.declarations += other.declarations;
        self.typed += other.typed;
        for (k, v) in &other.untyped {
            *self.untyped.entry(k).or_default() += v;
        }
    }
}

/// The typed declarations of one design unit and its bodies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypesUnit {
    pub id: UnitId,
    pub path: Arc<str>,
    pub origin: Origin,
    /// One line per typed declaration in tree order, unit first, then each
    /// body, with indented lines for predefined operations and alias
    /// members, then probed overload sets.
    pub lines: Vec<String>,
    pub metrics: TypeMetrics,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypesReport {
    /// Sorted like the bind report.
    pub units: Vec<TypesUnit>,
    /// Diagnostics of every stage up to typing, sorted by path, position
    /// and code.
    pub diagnostics: Vec<(Arc<str>, Diagnostic)>,
    /// The typing diagnostics alone.
    pub typing: Vec<(Arc<str>, Diagnostic)>,
    /// Diagnostics inside bundled units, when they were typed.
    pub bundled: Vec<(Arc<str>, Diagnostic)>,
    /// Counts over the host's units.
    pub metrics: TypeMetrics,
    /// Counts over the bundled units, when they were typed.
    pub bundled_metrics: TypeMetrics,
}

fn sort(list: &mut Vec<(Arc<str>, Diagnostic)>) {
    list.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    list.dedup();
}

/// Type every unit of the host's files, and with `bundled` the bundled
/// units too. For each name of `probe`, each host unit lists the overload
/// set of that name at the end of its declarative region after hiding by
/// profile.
pub fn report(db: &dyn Db, project: Project, bundled: bool, probe: &[Name]) -> TypesReport {
    let bind = super::narrow::bind_report(db, project, bundled);
    for unit in units_in_order(db, project) {
        let _ = arena_types(db, project, Arena::Unit(unit));
        if resolve::unit_id(db, unit).is_some_and(|u| u.kind == UnitKind::PackageInstance) {
            let _ = super::instance_types(db, project, resolve::Container::Unit(unit));
        }
    }
    let mut out = TypesReport {
        diagnostics: bind.diagnostics.clone(),
        bundled: bind.bundled.clone(),
        ..TypesReport::default()
    };
    let mut keyed = Vec::new();
    for &file in project.files(db).iter() {
        let path = file.path(db);
        let is_bundled = matches!(file.origin(db), Origin::Bundled(_));
        if is_bundled && !bundled {
            continue;
        }
        for s in file_units(db, file).units().iter() {
            let unit = UnitSource { file, ast: s.ast };
            let Some(id) = resolve::unit_id(db, unit) else {
                continue;
            };
            let rank = match s.kind {
                UnitKind::Architecture => 1,
                UnitKind::PackageBody => 2,
                _ => 0,
            };
            let key = (
                id.library.clone(),
                id.primary.clone(),
                rank,
                id.secondary.clone(),
                path.clone(),
                s.ordinal,
            );
            let mut r = Render::new(db, project, unit);
            let mut lines = Vec::new();
            let mut diags = Vec::new();
            for arena in arenas(db, unit) {
                r.arena(arena, &mut lines, &mut diags);
                if !is_bundled && let Some(label) = r.body_label(arena) {
                    let scope = ScopeId {
                        arena,
                        region: ItemTree::ROOT,
                    };
                    for name in probe {
                        r.probe(scope, Some(&label), name, &mut lines);
                    }
                }
            }
            if !is_bundled {
                let scope = ScopeId {
                    arena: Arena::Unit(unit),
                    region: ItemTree::ROOT,
                };
                for name in probe {
                    r.probe(scope, None, name, &mut lines);
                }
            }
            for d in diags {
                if is_bundled {
                    out.bundled.push((path.clone(), d));
                } else {
                    out.typing.push((path.clone(), d.clone()));
                    out.diagnostics.push((path.clone(), d));
                }
            }
            if is_bundled {
                out.bundled_metrics.add(&r.metrics);
            } else {
                out.metrics.add(&r.metrics);
            }
            keyed.push((
                key,
                TypesUnit {
                    id,
                    path: path.clone(),
                    origin: file.origin(db),
                    lines,
                    metrics: r.metrics,
                },
            ));
        }
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    out.units = keyed.into_iter().map(|(_, u)| u).collect();
    sort(&mut out.diagnostics);
    sort(&mut out.typing);
    sort(&mut out.bundled);
    out
}

/// The primary units of the host, each after those it names. A type or value
/// can be made of a chain of others, each of another unit: typing and
/// evaluation would nest once for each where the source has the units in the
/// other order, and so would finding what an edit leaves valid. None
/// where they are too few for that to matter.
pub(crate) fn units_in_order(db: &dyn Db, project: Project) -> Vec<UnitSource> {
    let mut units = Vec::new();
    for &file in project.files(db).iter() {
        if matches!(file.origin(db), Origin::Bundled(_)) {
            continue;
        }
        let stubs = file_units(db, file);
        let primary = stubs.units().iter().filter(|s| resolve::is_primary(s.kind));
        units.extend(primary.map(|s| UnitSource { file, ast: s.ast }));
    }
    if units.len() <= resolve::CHAIN {
        return Vec::new();
    }
    let at: FastMap<UnitSource, usize> = units.iter().enumerate().map(|(i, u)| (*u, i)).collect();
    let edges: Vec<Vec<usize>> = units
        .iter()
        .map(|&u| {
            let uses = &super::narrow::unit_bind_report(db, project, u).uses;
            let needs = resolve::used_units(u, uses);
            needs
                .iter()
                .filter_map(|(v, _)| at.get(v).copied())
                .collect()
        })
        .collect();
    let order = resolve::components(&edges).into_iter().flatten();
    order.map(|i| units[i]).collect()
}

/// The unit's arena, then every body, nested bodies after their parent.
fn arenas(db: &dyn Db, unit: UnitSource) -> Vec<Arena> {
    let mut out = vec![Arena::Unit(unit)];
    fn walk(db: &dyn Db, unit: UnitSource, b: BodyId, out: &mut Vec<Arena>) {
        out.push(Arena::Body(b));
        let body = hir::body(db, b);
        for n in hir::nested_bodies(&body, unit) {
            walk(db, unit, n, out);
        }
    }
    for &b in hir::bodies(db, unit).iter() {
        walk(db, unit, b, &mut out);
    }
    out
}

struct Render<'a> {
    db: &'a dyn Db,
    project: Project,
    unit: UnitSource,
    text: Arc<str>,
    names: FastMap<DeclKey, (String, String)>,
    /// The base type of each type printed, in words.
    bases: FastMap<DeclKey, String>,
    /// Which subtypes are unconstrained, of those asked about.
    unconstrained: super::element::Unconstrained,
    metrics: TypeMetrics,
}

/// The parts of an arena needed to print it.
struct Parts {
    data: Vec<DeclData>,
    exprs: Vec<Expr>,
    map: Arc<SourceMap>,
}

impl<'a> Render<'a> {
    fn new(db: &'a dyn Db, project: Project, unit: UnitSource) -> Self {
        Self {
            db,
            project,
            unit,
            text: unit.file.text(db),
            names: FastMap::default(),
            bases: FastMap::default(),
            unconstrained: Default::default(),
            metrics: TypeMetrics::default(),
        }
    }

    /// `lib.unit.path.name` and the kind word of a declaration.
    fn named(&mut self, k: &DeclKey) -> (String, String) {
        if let Some(x) = self.names.get(k) {
            return x.clone();
        }
        let text = resolve::describe(self.db, &Def::Decl(k.clone()), &k.name);
        let (path, kind) = match text.rsplit_once('@') {
            Some((p, k)) => (p.to_owned(), k.to_owned()),
            None => (text, "declaration".to_owned()),
        };
        self.names.insert(k.clone(), (path.clone(), kind.clone()));
        (path, kind)
    }

    fn path(&mut self, k: &DeclKey) -> String {
        self.named(k).0
    }

    fn ty(&mut self, t: &Ty) -> String {
        match t {
            Ty::Decl(k) => self.path(k),
            Ty::UniversalInteger => "universal_integer".into(),
            Ty::UniversalReal => "universal_real".into(),
            Ty::Error => "?".into(),
        }
    }

    fn signature(&mut self, s: &Signature) -> String {
        let params: Vec<String> = s.params.iter().map(|t| self.ty(t)).collect();
        let mut out = format!("[{}", params.join(", "));
        if let Some(r) = &s.result {
            if !params.is_empty() {
                out.push(' ');
            }
            out.push_str("return ");
            out.push_str(&self.ty(r));
        }
        out.push(']');
        out
    }

    fn resolution(&mut self, r: &ResolutionInd) -> String {
        match r {
            ResolutionInd::Function(k) => self.path(k),
            ResolutionInd::Element(r) => format!("({})", self.resolution(r)),
            ResolutionInd::Record(list) => {
                let parts: Vec<String> = list
                    .iter()
                    .map(|(n, r)| format!("{n} {}", self.resolution(r)))
                    .collect();
                format!("({})", parts.join(", "))
            }
            ResolutionInd::Unknown => "?".to_owned(),
        }
    }

    /// A subtype in words: resolution, mark, the constraint as written and
    /// the base type when the mark is not the base type itself.
    fn subtype(&mut self, s: &Subtype, constraint: &str) -> String {
        let mut out = String::new();
        if let Some(r) = &s.resolution
            && *r != ResolutionInd::Unknown
        {
            out.push_str(&self.resolution(r));
            out.push(' ');
        }
        match &s.mark {
            Some(m) => out.push_str(&self.path(m)),
            // A subtype without a mark is the base type.
            None => out.push_str(&self.base(&s.base)),
        }
        out.push_str(constraint);
        let base_is_mark = match (&s.mark, &s.base) {
            (Some(m), Ty::Decl(b)) => m == b,
            (None, _) => true,
            _ => false,
        };
        if !base_is_mark {
            out.push_str(" (base ");
            out.push_str(&self.base(&s.base));
            out.push(')');
        }
        out
    }

    /// A base type. Where its type declaration declares a subtype of an
    /// anonymous type, the name denotes that subtype, so the base type is
    /// `T'base` (LRM 5.3.2.1, 5.3.3).
    fn base(&mut self, t: &Ty) -> String {
        let Ty::Decl(k) = t else {
            return self.ty(t);
        };
        if let Some(x) = self.bases.get(k) {
            return x.clone();
        }
        let mut out = self.path(k);
        let (db, project) = (self.db, self.project);
        let named = Subtype {
            mark: Some(k.clone()),
            ..Subtype::of(t.clone())
        };
        let known = &mut self.unconstrained;
        if !super::unconstrained(&named, known, &mut |k| super::decl_type(db, project, k)) {
            out.push_str("'base");
        }
        self.bases.insert(k.clone(), out.clone());
        out
    }

    /// The constraint of the subtype `s` of an alias of a slice, whose name
    /// is `target`: the discrete range as written, and `_` for the
    /// constraint the object gives the elements beyond that of the type
    /// (LRM 6.6.2 c). Empty for another object.
    fn slice(&self, parts: &Parts, arena: Arena, target: ExprId, s: &Subtype) -> String {
        let expr = |e: ExprId| parts.exprs.get(e.0 as usize);
        let Some(Expr::Apply { prefix, args }) = expr(target) else {
            return String::new();
        };
        let [
            hir::Assoc {
                actual: hir::Actual::Expr(range),
                ..
            },
        ] = args.as_slice()
        else {
            return String::new();
        };
        // An attribute of a signal is no slice; the subtype of an element
        // has a mark, which an indexed name shows.
        if s.mark.is_some()
            || s.constraint.is_some()
            || matches!(expr(*prefix), Some(Expr::Attribute { .. }))
        {
            return String::new();
        }
        let mut out = format!("({})", self.source(&parts.map, *range));
        if let Some(c) = super::slice::element_constraint(self.db, self.project, arena, *prefix) {
            out.push_str(&shape(&c));
        }
        out
    }

    fn source(&self, map: &SourceMap, e: ExprId) -> String {
        let Some((start, end, _)) = map.expr_node(e) else {
            return String::new();
        };
        let raw = self.text.get(start..end).unwrap_or("");
        let mut out = String::new();
        for line in raw.lines() {
            let line = match line.find("--") {
                Some(i) if !line[..i].contains('"') => &line[..i],
                _ => line,
            };
            for word in line.split_whitespace() {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(word);
            }
        }
        out
    }

    /// The constraint of the subtype indication `e` as written.
    fn constraint_of(&self, parts: &Parts, e: ExprId) -> String {
        match parts.exprs.get(e.0 as usize) {
            Some(Expr::Subtype(si)) => match &si.constraint {
                Some(c) => self.constraint(parts, c),
                None => String::new(),
            },
            _ => String::new(),
        }
    }

    fn constraint(&self, parts: &Parts, c: &Constraint) -> String {
        match c {
            Constraint::Range(e) => format!(" range {}", self.source(&parts.map, *e)),
            Constraint::Array { index, element } => {
                let mut out = match index {
                    Some(list) => {
                        let items: Vec<String> =
                            list.iter().map(|e| self.source(&parts.map, *e)).collect();
                        format!("({})", items.join(", "))
                    }
                    None => "(open)".to_owned(),
                };
                if let Some(el) = element {
                    out.push_str(self.constraint(parts, el).trim_start());
                }
                out
            }
            Constraint::Record(list) => {
                let items: Vec<String> = list
                    .iter()
                    .map(|(n, c)| {
                        let n = n.as_ref().map_or_else(String::new, ToString::to_string);
                        let c = c
                            .as_ref()
                            .map_or_else(String::new, |c| self.constraint(parts, c));
                        format!("{n}{}", c.trim_start())
                    })
                    .collect();
                format!("({})", items.join(", "))
            }
        }
    }

    fn parts(&self, arena: Arena) -> Parts {
        match arena {
            Arena::Unit(u) => {
                let tree = hir::item_tree(self.db, u);
                let (exprs, map): (Arc<DeclExprs>, Arc<SourceMap>) =
                    hir::decl_exprs_with_source_map(self.db, u);
                let _ = tree;
                Parts {
                    data: exprs.decls.clone(),
                    exprs: exprs.exprs.clone(),
                    map,
                }
            }
            Arena::Body(b) => {
                let (body, map) = hir::body_with_source_map(self.db, b);
                Parts {
                    data: body.decl_data.clone(),
                    exprs: body.exprs.clone(),
                    map,
                }
            }
        }
    }

    fn arena(&mut self, arena: Arena, lines: &mut Vec<String>, diags: &mut Vec<Diagnostic>) {
        let types: Arc<ArenaTypes> = arena_types(self.db, self.project, arena);
        let parts = self.parts(arena);
        let table = super::arena::table(self.db, arena);
        for (i, t) in types.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            let Some(key) = table.key(d).cloned() else {
                continue;
            };
            if matches!(t, DeclTy::None) {
                continue;
            }
            self.count(t);
            let (path, kind) = self.named(&key);
            let data = parts.data.get(i).cloned().unwrap_or_default();
            let text = self.decl(&parts, &data, t, &key);
            lines.push(format!("{kind} {path} : {text}"));
            self.members(t, &key, lines);
        }
        let file = self.unit.file.id(self.db);
        let nodes = resolve::Nodes::default();
        for issue in &types.issues {
            let span = match issue.at {
                At::Expr(e) => parts.map.expr_node(e).map(|(s, e, _)| Span {
                    source: file,
                    range: s..e,
                }),
                At::Decl(d) => table
                    .key(d)
                    .and_then(|k| resolve::decl_span_in(self.db, &nodes, k)),
            }
            .unwrap_or(Span {
                source: file,
                range: 0..0,
            });
            diags.push(Diagnostic::error(issue.code, span, issue.message.clone()));
        }
    }

    fn count(&mut self, t: &DeclTy) {
        let m = &mut self.metrics;
        m.declarations += 1;
        match t {
            DeclTy::Untyped(u) => *m.untyped.entry(u.word()).or_default() += 1,
            _ => m.typed += 1,
        }
        match t {
            DeclTy::Type(td) if !matches!(td.kind, TypeKind::Incomplete { .. }) => {
                m.types += 1;
                m.implicit_ops += implicit_ops(self.db, self.project, &td.ty).len();
            }
            DeclTy::Subtype(_) => m.subtypes += 1,
            _ => {}
        }
    }

    fn decl(&mut self, parts: &Parts, data: &DeclData, t: &DeclTy, key: &DeclKey) -> String {
        match t {
            DeclTy::Type(td) => self.type_def(parts, data, td),
            DeclTy::Subtype(s) => {
                let c = match data {
                    DeclData::Subtype(e) => self.constraint_of(parts, *e),
                    _ => String::new(),
                };
                self.subtype(s, &c)
            }
            DeclTy::Object(s) => {
                let c = match data {
                    DeclData::Object { subtype, .. } | DeclData::File { subtype, .. } => {
                        self.constraint_of(parts, *subtype)
                    }
                    _ => String::new(),
                };
                self.subtype(s, &c)
            }
            DeclTy::Attribute(s) => self.subtype(s, ""),
            DeclTy::Subprogram(p) => self.signature(&p.signature()),
            DeclTy::Literal(t) | DeclTy::Unit(t) => self.ty(t),
            DeclTy::Alias(a) => match a {
                AliasTy::Object(s) => {
                    let c = match data {
                        DeclData::Alias {
                            subtype: Some(e), ..
                        } => self.constraint_of(parts, *e),
                        DeclData::Alias { target, .. } if s.constraint.is_none() => {
                            self.slice(parts, key.arena, *target, s)
                        }
                        _ => s.constraint.as_ref().map(shape).unwrap_or_default(),
                    };
                    format!("object {}", self.subtype(s, &c))
                }
                AliasTy::Type {
                    subtype,
                    of_subtype,
                } => {
                    let word = if *of_subtype { "subtype" } else { "type" };
                    format!("{word} {}", self.subtype(subtype, ""))
                }
                AliasTy::Subprogram { target, profile } => {
                    let target = self.overload(target);
                    format!("{target} {}", self.signature(&profile.signature()))
                }
                AliasTy::Other => "other".into(),
            },
            DeclTy::Untyped(u) => format!("untyped ({})", u.word()),
            DeclTy::None => String::new(),
        }
    }

    fn overload(&mut self, o: &Overload) -> String {
        match o {
            Overload::Decl(k) => self.path(k),
            Overload::Implicit(t, i) => {
                let ops = implicit_ops(self.db, self.project, t);
                let name = ops
                    .get(*i as usize)
                    .map_or_else(String::new, |op| op.name.to_string());
                format!("implicit {name} of {}", self.ty(t))
            }
        }
    }

    fn type_def(&mut self, parts: &Parts, data: &DeclData, td: &TypeDef) -> String {
        let hir_def = match data {
            DeclData::Type(d) => Some(d.clone()),
            _ => None,
        };
        let range = |r: &Self| match &hir_def {
            Some(HirTypeDef::Range(e) | HirTypeDef::Physical(e)) => {
                format!(" range {}", r.source(&parts.map, *e))
            }
            _ => String::new(),
        };
        match &td.kind {
            TypeKind::Enumeration { literals } => {
                let l: Vec<&str> = literals.iter().map(Name::as_str).collect();
                format!("enumeration ({})", l.join(", "))
            }
            TypeKind::Integer => format!("integer{}", range(self)),
            TypeKind::Floating => format!("floating{}", range(self)),
            TypeKind::Physical { units } => {
                let u: Vec<&str> = units.iter().map(Name::as_str).collect();
                format!("physical{} units ({})", range(self), u.join(", "))
            }
            TypeKind::Array {
                indices, element, ..
            } => {
                let written = match &hir_def {
                    Some(HirTypeDef::Array { indices, element }) => {
                        Some((indices.clone(), *element))
                    }
                    _ => None,
                };
                let mut items = Vec::new();
                for (n, index) in indices.iter().enumerate() {
                    let ty = match &index.subtype {
                        Some(s) => self.subtype(s, ""),
                        None => "?".into(),
                    };
                    if index.unbounded {
                        items.push(format!("{ty} range <>"));
                    } else {
                        let src = match written.as_ref().and_then(|w| w.0.get(n)) {
                            Some(hir::Index::Constrained(e)) => self.source(&parts.map, *e),
                            _ => String::new(),
                        };
                        items.push(format!("{src} : {ty}"));
                    }
                }
                let c = written
                    .map(|w| self.constraint_of(parts, w.1))
                    .unwrap_or_default();
                let element = self.subtype(element, &c);
                format!("array ({}) of {element}", items.join(", "))
            }
            TypeKind::Record { fields } => {
                let f: Vec<&str> = fields.iter().map(|(n, _)| n.as_str()).collect();
                format!("record ({})", f.join(", "))
            }
            TypeKind::Access { designated } => {
                let c = match &hir_def {
                    Some(HirTypeDef::Access(e)) => self.constraint_of(parts, *e),
                    _ => String::new(),
                };
                format!("access {}", self.subtype(designated, &c))
            }
            TypeKind::File { of, .. } => format!("file of {}", self.subtype(of, "")),
            TypeKind::Protected => "protected".into(),
            TypeKind::Incomplete { completed } => {
                if *completed {
                    "incomplete".into()
                } else {
                    "incomplete, never completed".into()
                }
            }
            TypeKind::Interface => "generic type".into(),
        }
    }

    /// The predefined operations of a type, and what an alias of a type
    /// brings along.
    fn members(&mut self, t: &DeclTy, key: &DeclKey, lines: &mut Vec<String>) {
        let _ = key;
        match t {
            DeclTy::Type(td) if !matches!(td.kind, TypeKind::Incomplete { .. }) => {
                for op in implicit_ops(self.db, self.project, &td.ty).iter() {
                    let sig = self.signature(&op.signature());
                    lines.push(format!("  implicit {} {sig}", op.name));
                }
            }
            DeclTy::Alias(AliasTy::Type { subtype, .. }) => {
                let brought = self.brings(&subtype.base);
                if !brought.is_empty() {
                    lines.push(format!("  brings {}", brought.join(" ")));
                }
            }
            _ => {}
        }
    }

    /// The designators an alias of a type or subtype implicitly aliases
    /// (LRM 6.6.3): the literals or units of the base type, then its
    /// predefined operations.
    fn brings(&mut self, base: &Ty) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        if let Some(td) = super::arena::type_def(self.db, self.project, base) {
            match &td.kind {
                TypeKind::Enumeration { literals } => {
                    out.extend(literals.iter().map(ToString::to_string));
                }
                TypeKind::Physical { units } => out.extend(units.iter().map(ToString::to_string)),
                _ => {}
            }
        }
        for op in implicit_ops(self.db, self.project, base).iter() {
            let n = op.name.to_string();
            if !out.contains(&n) {
                out.push(n);
            }
        }
        out
    }

    /// The path of the declaration of a labelled process or subprogram
    /// body, which names the place of its probes.
    fn body_label(&mut self, arena: Arena) -> Option<String> {
        let Arena::Body(b @ (BodyId::Process(..) | BodyId::Subprogram(..))) = arena else {
            return None;
        };
        let scope = hir::body_scope(self.db, b);
        let d = scope.decl?;
        let parent = scope.parent.map_or(Arena::Unit(b.unit()), Arena::Body);
        let key = super::arena::table(self.db, parent).key(d).cloned()?;
        Some(self.path(&key))
    }

    /// The overload set of `name` at the end of a region: the unit's
    /// declarative region, or the local declarations of a body.
    fn probe(&mut self, scope: ScopeId, at: Option<&str>, name: &Name, lines: &mut Vec<String>) {
        let set = overloads_at(self.db, self.project, scope, Pos::END, name);
        lines.push(match at {
            Some(at) => format!("overloads {name} in {at}"),
            None => format!("overloads {name}"),
        });
        let mut group: Vec<String> = Vec::new();
        for e in &set.visible {
            group.push(format!("  visible {}", self.entry(e)));
        }
        for (e, why) in &set.hidden {
            let what = self.entry(e);
            group.push(match why {
                Hidden::By(o) => format!("  hidden {what} by {}", self.overload(o)),
            });
        }
        for d in &set.other {
            group.push(format!("  other {}", resolve::describe(self.db, d, name)));
        }
        group.sort();
        lines.extend(group);
    }

    fn entry(&mut self, e: &Entry) -> String {
        let o = self.overload(&e.overload);
        match &e.signature {
            Some(s) => format!("{o} {}", self.signature(s)),
            None => o,
        }
    }
}

/// A constraint known only by its shape, as an alias inherits it from the
/// object it denotes: `_` stands for each range, whose text is elsewhere.
fn shape(c: &ConstraintShape) -> String {
    match c {
        ConstraintShape::Range => " range _".into(),
        ConstraintShape::Attribute => String::new(),
        ConstraintShape::Array { indices, element } => {
            let mut out = match indices {
                Some(n) => format!("({})", vec!["_"; *n as usize].join(", ")),
                None => "(open)".into(),
            };
            if let Some(e) = element {
                out.push_str(&shape(e));
            }
            out
        }
        ConstraintShape::Record(fields) => {
            let fields: Vec<String> = fields
                .iter()
                .map(|(n, c)| format!("{n}{}", shape(c)))
                .collect();
            format!("({})", fields.join(", "))
        }
    }
}

/// The line [`report`] prints for the declaration `key`, as
/// `kind lib.unit.name : type`, when it prints one: a declaration outside
/// an instance that typing gives a type, a profile or another fact. For the
/// language server's hover.
pub fn decl_line(db: &dyn Db, project: Project, key: &DeclKey) -> Option<String> {
    let arena = key.arena;
    let table = super::arena::table(db, arena);
    let d = table.find(key)?;
    if table.key(d) != Some(key) {
        return None;
    }
    let types: Arc<ArenaTypes> = arena_types(db, project, arena);
    let t = types.decls.get(d.0 as usize)?;
    if matches!(t, DeclTy::None) {
        return None;
    }
    let mut r = Render::new(db, project, arena.unit());
    let parts = r.parts(arena);
    let (path, kind) = r.named(key);
    let data = parts.data.get(d.0 as usize).cloned().unwrap_or_default();
    let text = r.decl(&parts, &data, t, key);
    Some(format!("{kind} {path} : {text}"))
}

/// The line [`report`] prints under a type for its `n`th predefined
/// operation, as `implicit name [profile]`. For the language server's
/// hover.
pub fn implicit_line(db: &dyn Db, project: Project, ty: &Ty, n: u32) -> Option<String> {
    // The operations of a universal type are named from STD.STANDARD,
    // where its operands' and results' types are declared.
    let unit = match ty {
        Ty::Decl(k) => k.arena.unit(),
        _ => super::lang_items_query(db, project)
            .items
            .values()
            .next()?
            .arena
            .unit(),
    };
    let ops = implicit_ops(db, project, ty);
    let op = ops.get(n as usize)?;
    let mut r = Render::new(db, project, unit);
    let sig = r.signature(&op.signature());
    Some(format!("implicit {} {sig}", op.name))
}

/// The diagnostics of typing the declarations of one unit and its bodies,
/// as [`report`] gives them, without the lines.
pub fn unit_diagnostics(db: &dyn Db, project: Project, unit: UnitSource) -> Vec<Diagnostic> {
    let file = unit.file.id(db);
    let nodes = resolve::Nodes::default();
    let mut out = Vec::new();
    for arena in arenas(db, unit) {
        let types: Arc<ArenaTypes> = arena_types(db, project, arena);
        if types.issues.is_empty() {
            continue;
        }
        let map = match arena {
            Arena::Unit(u) => hir::decl_exprs_with_source_map(db, u).1,
            Arena::Body(b) => hir::body_with_source_map(db, b).1,
        };
        let table = super::arena::table(db, arena);
        for issue in &types.issues {
            let span = match issue.at {
                At::Expr(e) => map.expr_node(e).map(|(s, e, _)| Span {
                    source: file,
                    range: s..e,
                }),
                At::Decl(d) => table
                    .key(d)
                    .and_then(|k| resolve::decl_span_in(db, &nodes, k)),
            }
            .unwrap_or(Span {
                source: file,
                range: 0..0,
            });
            out.push(Diagnostic::error(issue.code, span, issue.message.clone()));
        }
    }
    out
}
