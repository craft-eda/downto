//! The generic maps of package and subprogram instantiations (LRM 1076-2008
//! 4.4, 4.9, 6.5.6.2, 6.5.7.2), the defaults of interface subprograms (LRM
//! 6.5.4) and calls of uninstantiated subprograms (LRM 4.2.1).
//!
//! The actuals of generic types and packages are read by the type stage
//! ([`crate::ty::instance_types`]), which substitutes them. Here each
//! association is checked against its formal within the instance:
//!
//! - a constant actual is typed with the formal's type, the generic types
//!   before it substituted;
//! - a type actual must denote a type or subtype;
//! - a subprogram actual must denote a subprogram whose profile conforms
//!   to the formal's (LRM 4.10), and an unassociated formal with `is <>`
//!   takes the subprogram of its designator with a conforming profile
//!   directly visible at the instantiation;
//! - a package actual must denote an instance of the formal's package;
//! - a formal is associated at most once, no positional actual is left
//!   over, and a formal without an actual needs a default: a constant its
//!   default expression, a subprogram its interface subprogram default; a
//!   type or package has none.
//!
//! The generic maps of entities, components and blocks are checked in
//! [`super::conc`], which uses the rules for the kinds of actuals here.
use super::code;
use super::engine::{Engine, Want};
use super::model::Deferral;
use crate::base::{FastMap, FastSet, Name};
use crate::hir::{
    Actual, Assoc, DeclId, DeclKind, Expr, ExprId, ItemTree, Literal, RegionData, SubprogramDefault,
};
use crate::resolve::{Arena, Container, DeclKey, Def, Res};
use crate::ty::{self, AliasTy, DeclTy, Formal, Overload, Profile, Uninstantiated};
use std::rc::Rc;

/// The instantiation a generic map belongs to.
pub(super) enum Site {
    /// A package instance unit, the root of this arena.
    Unit,
    /// A package instance or subprogram instance declaration of this
    /// arena.
    Decl(DeclId),
}

/// The generic subprograms of a generic list that share their designator with
/// another one, by the designator, as indices of the list.
pub(super) fn overloaded<'n>(
    formals: impl Iterator<Item = (&'n Name, &'n DeclKind)>,
) -> FastMap<&'n Name, Vec<usize>> {
    let mut out: FastMap<&Name, Vec<usize>> = FastMap::default();
    for (i, (n, kind)) in formals.enumerate() {
        if matches!(kind, DeclKind::InterfaceSubprogram { .. }) {
            out.entry(n).or_default().push(i);
        }
    }
    out.retain(|_, same| same.len() > 1);
    out
}

impl Engine<'_> {
    /// Check the generic map of a package instance unit, if this arena is
    /// one.
    pub(super) fn unit_instance(&mut self) {
        let Arena::Unit(u) = self.arena else { return };
        let exprs = crate::hir::decl_exprs(self.db, u);
        if let Some(RegionData::Instance {
            uninstantiated,
            generic_map,
        }) = exprs.regions.get(ItemTree::ROOT.0 as usize)
        {
            let map = generic_map.clone().unwrap_or_default();
            self.instantiation(Site::Unit, *uninstantiated, &map);
        }
    }

    /// Whether the declaration `d` of this arena is a package or
    /// subprogram instantiation, not an interface package.
    pub(super) fn instantiated(&self, d: DeclId) -> bool {
        let Some(k) = self.table.key(d) else {
            return false;
        };
        matches!(
            crate::resolve::decl_kind_query(self.db, k.arena.unit().file, k.clone()),
            Some(
                DeclKind::PackageInstance
                    | DeclKind::Subprogram {
                        form: crate::hir::SubprogramForm::Instance,
                        ..
                    }
            )
        )
    }

    /// Whether this arena is the body of the subprogram `u`, or of a
    /// subprogram or process inside it. A subprogram's generic list and
    /// parameters declare nothing that instantiates.
    fn inside_subprogram(&self, u: &DeclKey) -> bool {
        let mut arena = self.arena;
        while let Arena::Body(b) = arena {
            let parent = match crate::hir::body_scope(self.db, b).parent {
                Some(p) => Arena::Body(p),
                None => Arena::Unit(b.unit()),
            };
            if let Some(d) = crate::hir::body_scope(self.db, b).decl
                && matches!(b, crate::hir::BodyId::Subprogram(..))
            {
                let (file, ast, key) = super::split(parent);
                let table = crate::resolve::table_query(self.db, file, ast, key);
                if let Some(k) = table.key(d)
                    && (k == u
                        || crate::resolve::resolved(self.db, self.project, parent)
                            .specs
                            .iter()
                            .any(|(body, spec)| body == k && spec == u))
                {
                    return true;
                }
            }
            arena = parent;
        }
        false
    }

    /// Check the generic map of the instantiation `site` whose
    /// uninstantiated unit is named by `name`.
    pub(super) fn instantiation(&mut self, site: Site, name: ExprId, map: &[Assoc]) {
        let container = match site {
            Site::Unit => match self.arena {
                Arena::Unit(u) => Container::Unit(u),
                Arena::Body(_) => return,
            },
            Site::Decl(d) => match self.table.key(d) {
                Some(k) => Container::Decl(k.clone()),
                None => return defer_map(self, map),
            },
        };
        let types = ty::instance_types(self.db, self.project, container.clone());
        let Some(of) = types.of.clone() else {
            // The name did not resolve to a package or to one uninstantiated
            // subprogram: name resolution reported it.
            return defer_map(self, map);
        };
        if let Uninstantiated::Subprogram(u) = &of
            && self.inside_subprogram(u)
        {
            let n = self.name_words(name);
            self.issue(
                code::NOT_UNINSTANTIATED,
                name,
                format!(
                    "{n} is instantiated inside itself: in the instance its name denotes the \
                     instance, not an uninstantiated subprogram (LRM 4.4)"
                ),
            );
            return defer_map(self, map);
        }
        let formals = &types.formals;
        if formals.is_empty() {
            let what = match of {
                Uninstantiated::Package(_) => "package (LRM 4.7, 4.9)",
                Uninstantiated::Subprogram(_) => "subprogram (LRM 4.2.1, 4.4)",
            };
            let n = self.name_words(name);
            self.issue(
                code::NOT_UNINSTANTIATED,
                name,
                format!("{n} is not an uninstantiated {what}"),
            );
            return defer_map(self, map);
        }
        // The instantiation repeats the subprogram kind (LRM 4.4).
        if let (Container::Decl(k), Uninstantiated::Subprogram(u)) = (&container, &of) {
            let function = |s: &Self, k: &DeclKey| match crate::resolve::decl_kind_query(
                s.db,
                k.arena.unit().file,
                k.uninstantiated(),
            ) {
                Some(DeclKind::Subprogram { function, .. }) => Some(function),
                _ => None,
            };
            if let (Some(a), Some(b)) = (function(self, k), function(self, u))
                && a != b
            {
                let n = self.name_words(name);
                let (is, not) = if b {
                    ("function", "procedure")
                } else {
                    ("procedure", "function")
                };
                self.issue(
                    code::NOT_UNINSTANTIATED,
                    name,
                    format!("{n} is a {is}, not a {not}: an instantiation repeats the kind of the subprogram it instantiates (LRM 4.4)"),
                );
                return defer_map(self, map);
            }
        }
        // Which formal each association is for.
        let mut given: Vec<Option<usize>> = vec![None; formals.len()];
        let mut work: Vec<(usize, ExprId)> = Vec::new();
        let mut unresolved = false;
        // A generic type without an actual leaves the formals after it of
        // unknown type: only its absence is reported.
        let complete = formals
            .iter()
            .all(|f| f.kind != DeclKind::InterfaceType || types.actual(&f.key).is_some());
        let overloaded = overloaded(formals.iter().map(|f| (&f.key.name, &f.kind)));
        // The designators of which an association did not tell its formal.
        let mut untold: FastSet<&Name> = FastSet::default();
        for (i, a) in map.iter().enumerate() {
            let at = a.formal.unwrap_or(match a.actual {
                Actual::Expr(x) | Actual::Inertial(x) => x,
                _ => name,
            });
            let f = match a.formal {
                Some(f) => match self.res.get(&f) {
                    Some(Res::Formal(Some(Def::Decl(k)))) => {
                        let k = k.uninstantiated();
                        formals.iter().position(|x| x.key == k)
                    }
                    // Reported by name resolution.
                    _ => None,
                },
                None => {
                    if i >= formals.len() {
                        self.issue(
                            code::ASSOCIATION,
                            at,
                            format!(
                                "too many actuals: the generic list has {} generics (LRM 6.5.7.2)",
                                formals.len()
                            ),
                        );
                    }
                    (i < formals.len()).then_some(i)
                }
            };
            let Some(f) = f else {
                unresolved |= a.formal.is_some();
                if let Actual::Expr(x) = a.actual {
                    self.defer_tree(x, Deferral::Association);
                }
                continue;
            };
            let mut f = f;
            if a.formal.is_some()
                && let Some(same) = overloaded.get(&formals[f].key.name)
            {
                let Actual::Expr(x) = a.actual else {
                    continue;
                };
                let profiles = same.iter().map(|&j| {
                    match ty::formal_type(self.db, self.project, &container, &formals[j].key) {
                        DeclTy::Subprogram(p) if complete => Some(p),
                        _ => None,
                    }
                });
                let profiles: Vec<_> = profiles.collect();
                let Some(j) = self.overloaded_formal(&formals[f], &profiles, x) else {
                    untold.insert(&formals[f].key.name);
                    self.defer_tree(x, Deferral::Association);
                    continue;
                };
                f = same[j];
            }
            if given[f].is_some() {
                let n = &formals[f].key.name;
                self.issue(
                    code::ASSOCIATION,
                    at,
                    format!("generic {n} is associated more than once (LRM 6.5.7.2)"),
                );
                continue;
            }
            given[f] = Some(i);
            if let Actual::Expr(x) = a.actual {
                work.push((f, x));
            }
        }
        for &(f, x) in &work {
            let formal = &formals[f];
            match &formal.kind {
                DeclKind::InterfaceType => {
                    self.type_actual(x);
                }
                DeclKind::InterfacePackage { .. } => {
                    self.package_actual(ty::Associating::Instance(&container), formal, x)
                }
                DeclKind::InterfaceSubprogram { .. } if complete => {
                    self.subprogram_actual(&container, formal, x)
                }
                DeclKind::InterfaceObject { .. } if complete => {
                    let substituted =
                        ty::formal_type(self.db, self.project, &container, &formal.key);
                    let want = match &substituted {
                        DeclTy::Object(s) if !self.unknown(&s.base) => Want::Ty(s.base.clone()),
                        _ => Want::Unknown,
                    };
                    self.check(x, &want);
                    // An aggregate with others needs a formal of a fully
                    // constrained array subtype (LRM 9.3.3.3 a): the subtype
                    // the formal has in the instance, with each generic type
                    // and generic package replaced by its actual.
                    if let DeclTy::Object(s) = &substituted {
                        self.map_aggregate(s, x);
                    }
                }
                _ => self.defer_tree(x, Deferral::Association),
            }
        }
        // Formals without an actual, or with `open` (LRM 6.5.6.2).
        for (f, formal) in formals.iter().enumerate() {
            let open = given[f].is_some_and(|i| matches!(map[i].actual, Actual::Open));
            if given[f].is_some() && !open {
                continue;
            }
            let n = &formal.key.name;
            let missing = match &formal.kind {
                DeclKind::InterfaceObject { default, .. } => !default,
                DeclKind::InterfaceType | DeclKind::InterfacePackage { .. } => true,
                DeclKind::InterfaceSubprogram { default, .. } => match default {
                    SubprogramDefault::None => true,
                    SubprogramDefault::Name => false,
                    SubprogramDefault::Box => {
                        if complete && !untold.contains(n) {
                            self.box_default(&container, formal, name);
                        }
                        false
                    }
                },
                _ => false,
            };
            // A formal named wrongly may have been meant for this one.
            if missing && !unresolved && !untold.contains(n) {
                let at = given[f].and_then(|i| map[i].formal).unwrap_or(name);
                self.issue(
                    code::MISSING_ACTUAL,
                    at,
                    format!("generic {n} has no actual and no default (LRM 6.5.6.2)"),
                );
            }
        }
    }

    fn name_words(&self, e: ExprId) -> String {
        match self.expr(e) {
            Expr::Name(n) => n.to_string(),
            Expr::Selected {
                suffix: Some(s), ..
            } => s.to_string(),
            _ => "the name".to_owned(),
        }
    }

    /// The type mark of the actual `x` of a generic type: that of its
    /// subtype indication, written with constraints as indexing or not.
    pub(super) fn actual_mark(&self, x: ExprId) -> ExprId {
        let mut mark = match self.expr(x) {
            Expr::Subtype(si) => si.mark,
            _ => x,
        };
        let mut depth = 0;
        while let Expr::Apply { prefix, .. } = self.expr(mark)
            && depth < 64
        {
            mark = prefix;
            depth += 1;
        }
        mark
    }

    /// Type the actual `x` of a generic type, a subtype indication (LRM
    /// 6.5.7.2), and give the subtype it denotes.
    pub(super) fn type_actual(&mut self, x: ExprId) -> Option<ty::Subtype> {
        let top = match self.expr(x) {
            Expr::Subtype(si) => si.mark,
            _ => x,
        };
        // A type mark with constraints written as indexing:
        // `bit_vector(1 downto 0)`, `t(open)(3 downto 0)`, `r(f(0 to 1))`.
        let mut mark = top;
        let mut applied = false;
        let mut depth = 0;
        while let Expr::Apply { prefix, .. } = self.expr(mark)
            && depth < 64
        {
            applied = true;
            mark = prefix;
            depth += 1;
        }
        let def = match self.res.get(&mark) {
            Some(Res::Def(d)) => d.clone(),
            _ => return None,
        };
        let is_type = match &def {
            Def::Decl(k) => {
                matches!(
                    crate::resolve::decl_kind_query(
                        self.db,
                        k.arena.unit().file,
                        k.uninstantiated()
                    ),
                    Some(DeclKind::Type(_) | DeclKind::Subtype | DeclKind::InterfaceType)
                ) || matches!(
                    ty::decl_type(self.db, self.project, k),
                    DeclTy::Alias(AliasTy::Type { .. }) | DeclTy::Untyped(_)
                )
            }
            _ => false,
        };
        if !is_type {
            let n = self.name_words(mark);
            self.issue(
                code::GENERIC_ACTUAL,
                mark,
                format!("the actual of a generic type must denote a type or subtype, and {n} does not (LRM 6.5.7.2)"),
            );
            return None;
        }
        // The expressions of its constraint, typed here.
        if applied {
            let t = self.mark(mark);
            if let Some(Ok((_, c))) = crate::hir::applied_constraint(&|e| self.expr(e), top) {
                self.constraint(&c, t);
            }
        } else {
            self.subtype(x);
        }
        // The subtype, checked by the rules of every subtype indication
        // (LRM 6.3, DT0309).
        // Only the issues within the actual: those of the declarations it
        // denotes are reported where they are typed, once.
        let (sub, issues) = ty::type_actual(self.db, self.project, self.arena, x);
        if !issues.is_empty() {
            let within = self.tree_of(x);
            for i in issues {
                if let ty::At::Expr(e) = i.at
                    && within.contains(&e)
                {
                    self.issue(i.code, e, i.message);
                }
            }
        }
        sub
    }

    /// The expressions of the tree rooted at `x`, subtype indications and
    /// their constraints included. Each expression is visited once, so the
    /// work is linear in the size of the tree.
    fn tree_of(&self, x: ExprId) -> FastSet<ExprId> {
        let seen = crate::hir::expr_trees(|e| self.expr(e), vec![x]);
        self.db.note_steps("generic type actual tree", seen.len());
        seen
    }

    /// The actual of a generic package: an instance of the formal's
    /// uninstantiated package (LRM 6.5.7.2). The match of the generic maps
    /// is checked in a package or subprogram instantiation.
    pub(super) fn package_actual(&mut self, at: ty::Associating<'_>, formal: &Formal, x: ExprId) {
        let Some(Res::Def(def)) = self.res.get(&x).cloned() else {
            return;
        };
        let n = self.name_words(x);
        let Some(actual) = crate::resolve::container_of(self.db, self.project, &def) else {
            self.issue(
                code::GENERIC_ACTUAL,
                x,
                format!("{n} is not a package instance (LRM 6.5.7.2)"),
            );
            return;
        };
        let instantiation = matches!(at, ty::Associating::Instance(_));
        let wanted = ty::interface_package(self.db, self.project, at, &formal.key);
        let plain = match &actual {
            Container::Unit(u) => {
                crate::resolve::unit_id(self.db, *u).map(|i| i.kind)
                    == Some(crate::index::UnitKind::Package)
            }
            Container::Decl(k) => matches!(
                crate::resolve::decl_kind_query(self.db, k.arena.unit().file, k.uninstantiated()),
                Some(DeclKind::Package { .. })
            ),
        };
        let found = ty::instance_types(self.db, self.project, actual.clone());
        if let (Some(Uninstantiated::Package(w)), Some(Uninstantiated::Package(f))) =
            (&wanted.of, &found.of)
            && !ty::same_package(self.db, self.project, w, f)
        {
            self.issue(
                code::GENERIC_ACTUAL,
                x,
                format!(
                    "{n} is not an instance of the package of generic {} (LRM 6.5.7.2)",
                    formal.key.name
                ),
            );
        } else if instantiation
            && let Some(g) = ty::interface_map_mismatch(self.db, self.project, &wanted, &actual)
        {
            self.issue(
                code::GENERIC_ACTUAL,
                x,
                format!(
                    "the actual of generic {} in {n} does not match the generic map of generic {} (LRM 6.5.7.2)",
                    g.name, formal.key.name
                ),
            );
        } else if wanted.of.is_some() && found.of.is_none() && plain {
            // A package that is not an instance, the uninstantiated package
            // itself included.
            self.issue(
                code::GENERIC_ACTUAL,
                x,
                format!("{n} is not a package instance (LRM 6.5.7.2)"),
            );
        }
    }

    /// The actual of a generic subprogram: a name denoting a subprogram
    /// whose profile conforms to the formal's (LRM 6.5.7.2, 4.10).
    fn subprogram_actual(&mut self, site: &Container, formal: &Formal, x: ExprId) {
        let DeclTy::Subprogram(p) = ty::formal_type(self.db, self.project, site, &formal.key)
        else {
            return;
        };
        if self.profile_unknown(&p) {
            return;
        }
        // A predefined attribute that denotes a function may be the actual
        // (LRM 6.5.7.2); its profile is the attribute slice's to check.
        if matches!(self.expr(x), Expr::Attribute { .. }) {
            self.defer_tree(x, Deferral::Attribute);
            return;
        }
        // A name that did not resolve is left.
        let Some((candidates, shown)) = self.named_subprograms(x) else {
            return;
        };
        if let Some(o) = self.choose(x, &p, &candidates, &shown, formal, false) {
            self.out
                .generic_subprograms
                .push((site.clone(), formal.key.clone(), o));
        }
    }

    /// Which of the generic subprograms with the designator of `formal`, whose
    /// profiles in the instance are `profiles`, a formal part with this
    /// designator and the actual `x` names: they are no homographs (LRM 12.3),
    /// so it is the one that the actual conforms to (LRM 6.5.7.2, 12.5). None
    /// where that is not known, or not one alone; an actual that conforms to
    /// none is reported.
    pub(super) fn overloaded_formal(
        &mut self,
        formal: &Formal,
        profiles: &[Option<Profile>],
        x: ExprId,
    ) -> Option<usize> {
        let mut known = Vec::with_capacity(profiles.len());
        for p in profiles {
            let p = p.as_ref().filter(|p| !self.profile_unknown(p))?;
            known.push(p);
        }
        let (candidates, shown) = self.named_subprograms(x)?;
        if candidates.iter().any(|(_, c)| self.profile_unknown(c)) {
            return None;
        }
        let fits = |p: &Profile| candidates.iter().any(|(_, c)| conforms(p, c));
        let mut fitting = (0..known.len()).filter(|&i| fits(known[i]));
        match (fitting.next(), fitting.next()) {
            (Some(i), None) => Some(i),
            (Some(_), Some(_)) => None,
            (None, _) => {
                self.choose(x, known.first()?, &candidates, &shown, formal, false);
                None
            }
        }
    }

    /// The subprograms a subprogram name denotes, by its designator, with
    /// their profiles, and the designator for messages. An operator symbol
    /// denotes the operators of its designator visible at the place.
    pub(super) fn named_subprograms(
        &mut self,
        x: ExprId,
    ) -> Option<(Vec<(Overload, Profile)>, String)> {
        let name = match self.expr(x) {
            Expr::Name(n) => n,
            Expr::Selected {
                suffix: Some(n), ..
            } => n,
            Expr::Literal(Literal::String(s)) => {
                let n = Name::new(&format!("\"{s}\""));
                return Some((self.visible(&n), n.to_string()));
            }
            _ => return None,
        };
        let defs = match self.res.get(&x).cloned()? {
            Res::Overloaded(defs) => defs.to_vec(),
            Res::Def(d) => vec![d],
            _ => return None,
        };
        Some((self.expand_defs(&defs, &name), name.to_string()))
    }

    /// An unassociated generic subprogram with `is <>`: the subprogram of
    /// its designator with a conforming profile directly visible at the
    /// instantiation (LRM 6.5.6.2).
    fn box_default(&mut self, site: &Container, formal: &Formal, at: ExprId) {
        let DeclTy::Subprogram(p) = ty::formal_type(self.db, self.project, site, &formal.key)
        else {
            return;
        };
        if self.profile_unknown(&p) {
            return;
        }
        let candidates = self.visible(&formal.key.name);
        let shown = formal.key.name.to_string();
        if let Some(o) = self.choose(at, &p, &candidates, &shown, formal, true) {
            self.out
                .generic_subprograms
                .push((site.clone(), formal.key.clone(), o));
        }
    }

    /// Report unless exactly one candidate conforms to `p`; return that
    /// one.
    pub(super) fn choose(
        &mut self,
        at: ExprId,
        p: &Profile,
        candidates: &[(Overload, Profile)],
        shown: &str,
        formal: &Formal,
        default: bool,
    ) -> Option<Overload> {
        if candidates.iter().any(|(_, c)| self.profile_unknown(c)) {
            return None;
        }
        let fits: Vec<&Overload> = candidates
            .iter()
            .filter(|(_, c)| conforms(p, c))
            .map(|(o, _)| o)
            .collect();
        let n = &formal.key.name;
        let how = if default {
            " for the default <> of"
        } else {
            " for"
        };
        match fits.as_slice() {
            [one] => return Some((*one).clone()),
            [] => self.issue(
                code::GENERIC_ACTUAL,
                at,
                format!(
                    "no visible subprogram {shown} has a profile conforming to generic {n}{} (LRM 6.5.6.2, 4.10)",
                    if default { " (default <>)" } else { "" }
                ),
            ),
            many => {
                let list: Vec<String> = many
                    .iter()
                    .take(4)
                    .map(|o| {
                        let o = (*o).clone();
                        self.describe(&o)
                    })
                    .collect();
                self.issue(
                    code::AMBIGUOUS,
                    at,
                    format!(
                        "ambiguous subprogram {shown}{how} generic {n}: {} conform: {}",
                        many.len(),
                        list.join("; ")
                    ),
                );
            }
        }
        None
    }

    pub(super) fn profile_unknown(&mut self, p: &Profile) -> bool {
        let types: Vec<ty::Ty> = p
            .params
            .iter()
            .map(|x| x.subtype.base.clone())
            .chain(p.result.iter().map(|r| r.base.clone()))
            .collect();
        types.iter().any(|t| self.unknown(t))
    }

    /// The overloadable declarations of `name` visible at the place, with
    /// their profiles.
    pub(super) fn visible(&mut self, name: &Name) -> Vec<(Overload, Profile)> {
        let (scope, pos) = self.place;
        let o = ty::overloads_at(self.db, self.project, scope, pos, name);
        let list: Vec<Overload> = o.visible.iter().map(|e| e.overload.clone()).collect();
        list.into_iter()
            .filter_map(|ov| self.profile_of(&ov).map(|p| (ov, p)))
            .collect()
    }

    fn expand_defs(&mut self, defs: &[Def], name: &Name) -> Vec<(Overload, Profile)> {
        let mut out = Vec::new();
        for d in defs {
            match d {
                Def::Decl(k) => {
                    let ov = Overload::Decl(k.clone());
                    if let Some(p) = self.profile_of(&ov) {
                        out.push((ov, p));
                    }
                }
                Def::Implicit(k) => {
                    let t = ty::implicit_type(self.db, self.project, k);
                    let ops = ty::implicit_ops(self.db, self.project, &t);
                    for (i, op) in ops.iter().enumerate() {
                        if op.name == *name {
                            out.push((Overload::Implicit(t.clone(), i as u32), ty::op_profile(op)));
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    fn profile_of(&mut self, ov: &Overload) -> Option<Profile> {
        match ov {
            Overload::Decl(k) => match ty::decl_type(self.db, self.project, k) {
                DeclTy::Subprogram(p) | DeclTy::Alias(AliasTy::Subprogram { profile: p, .. }) => {
                    Some(p)
                }
                _ => None,
            },
            Overload::Implicit(t, i) => {
                let ops = ty::implicit_ops(self.db, self.project, t);
                ops.get(*i as usize).map(ty::op_profile)
            }
        }
    }

    /// The default subprogram name of an interface subprogram declaration
    /// must denote a subprogram with a conforming profile (LRM 6.5.4).
    pub(super) fn interface_default(&mut self, d: DeclId, e: ExprId) {
        let Some(key) = self.table.key(d).cloned() else {
            return;
        };
        let DeclTy::Subprogram(p) = ty::decl_type(self.db, self.project, &key) else {
            return;
        };
        let Some((candidates, shown)) = self.named_subprograms(e) else {
            return;
        };
        if candidates.iter().any(|(_, c)| self.profile_unknown(c)) {
            return;
        }
        let mut fits = candidates.iter().filter(|(_, c)| conforms(&p, c));
        let (first, second) = (fits.next(), fits.next());
        if let (Some((o, _)), None) = (first, second) {
            let o = o.clone();
            self.out.default_subprograms.push((key.clone(), o));
        }
        if first.is_none() {
            self.issue(
                code::GENERIC_ACTUAL,
                e,
                format!(
                    "no visible subprogram {shown} has a profile conforming to {} (LRM 6.5.4, 4.10)",
                    key.name
                ),
            );
        }
    }

    /// Callees of a name, without the uninstantiated subprograms, which
    /// may not be called except recursively within their own body (LRM
    /// 4.2.1, 9.3.4, 10.7). When only such subprograms remain the call is
    /// reported here and the name is not typed further.
    pub(super) fn callable(
        &mut self,
        e: ExprId,
        list: Vec<Rc<super::engine::Callee>>,
    ) -> Option<Vec<Rc<super::engine::Callee>>> {
        let generic = |s: &mut Self, ov: &Overload| match ov {
            Overload::Decl(k) => ty::is_uninstantiated_subprogram(s.db, k) && !s.within_body_of(k),
            Overload::Implicit(..) => false,
        };
        if !list.iter().any(|c| generic(self, &c.ov)) {
            return Some(list);
        }
        let n = list.len();
        let mut kept = Vec::with_capacity(n);
        let mut dropped = None;
        for c in list {
            if generic(self, &c.ov) {
                dropped.get_or_insert_with(|| c.ov.clone());
            } else {
                kept.push(c);
            }
        }
        if kept.is_empty()
            && let Some(Overload::Decl(k)) = dropped
        {
            self.issue(
                code::UNINSTANTIATED_CALL,
                e,
                format!(
                    "{} is an uninstantiated subprogram: only an instance of it may be called (LRM 4.2.1)",
                    k.name
                ),
            );
            return None;
        }
        Some(kept)
    }

    /// Whether the place is within the body of the subprogram `k`.
    fn within_body_of(&self, k: &DeclKey) -> bool {
        let mut arena = self.arena;
        while let Arena::Body(b @ crate::hir::BodyId::Subprogram(u, _)) = arena {
            let scope = crate::hir::body_scope(self.db, b);
            let parent = scope.parent.map_or(Arena::Unit(u), Arena::Body);
            if let Some(d) = scope.decl {
                let (file, ast, key) = super::split(parent);
                let t = crate::resolve::table_query(self.db, file, ast, key);
                if t.key(d).is_some_and(|x| x.name == k.name) {
                    return true;
                }
            }
            arena = parent;
        }
        false
    }
}

/// Whether two profiles conform: both functions or both procedures, the
/// same parameter and result base types, and the same class and mode at
/// each position (LRM 4.10).
fn conforms(a: &Profile, b: &Profile) -> bool {
    a.function == b.function
        && a.params.len() == b.params.len()
        && a.params.iter().zip(&b.params).all(|(x, y)| {
            x.subtype.base == y.subtype.base && x.class == y.class && x.mode == y.mode
        })
        && a.result.as_ref().map(|r| &r.base) == b.result.as_ref().map(|r| &r.base)
}

fn defer_map(e: &mut Engine<'_>, map: &[Assoc]) {
    for a in map {
        if let Actual::Expr(x) | Actual::Inertial(x) = a.actual {
            e.defer_tree(x, Deferral::Association);
        }
    }
}

impl Engine<'_> {
    /// The instance a type is seen through, as a prefix of its name in
    /// messages: two instances of one package declare distinct types of
    /// one name.
    pub(super) fn instance_prefix(&self, k: &DeclKey) -> String {
        match k.instance.as_deref().map(|i| &i.container) {
            Some(Container::Decl(c)) => format!("{}.", c.name),
            Some(Container::Unit(u)) => crate::resolve::unit_id(self.db, *u)
                .map(|id| format!("{}.", id.primary))
                .unwrap_or_default(),
            None => String::new(),
        }
    }
}
