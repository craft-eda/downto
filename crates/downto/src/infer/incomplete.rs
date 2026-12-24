//! Names of a type declared by an incomplete type declaration used before
//! the end of its full declaration (LRM 1076-2008 5.4.2).

use super::engine::Engine;
use super::model::Issue;
use crate::base::strict;
use crate::hir::{self, DeclData, DeclId, Expr, ExprId, ItemTree, TypeDef};
use crate::resolve::{Arena, DeclKey, Def, NameUse, Res, Site, table_query};
use crate::ty::{At, code};
use std::collections::{HashMap, HashSet};

impl Engine<'_> {
    /// Report each name of this arena that denotes a type declared by an
    /// incomplete type declaration, at a place before its full declaration,
    /// other than the type mark of the designated subtype of an access type
    /// definition (LRM 5.4.2). Typing reports a type mark of a subtype
    /// indication already (`typed`), and name resolution a use inside the
    /// full declaration, so those are not reported again; neither is a name
    /// resolved without a place, as in a use clause.
    pub(super) fn inc_uses(
        &mut self,
        tree: &ItemTree,
        uses: &[NameUse],
        typed: &[crate::ty::Issue],
    ) {
        let fulls = self.inc_visible();
        if fulls.is_empty() {
            return;
        }
        self.db.note_steps("incomplete type check", uses.len());
        let mut skip = HashSet::new();
        let mut aliased = HashSet::new();
        for i in 0..tree.decls.len() {
            if let DeclData::Alias { target, .. } = self.src.decl(DeclId(i as u32)) {
                aliased.insert(*target);
            }
            if let DeclData::Type(TypeDef::Access(e)) = self.src.decl(DeclId(i as u32)) {
                match self.src.expr(*e) {
                    Expr::Subtype(si) if si.constraint.is_none() && si.resolution.is_none() => {
                        skip.insert(si.mark);
                    }
                    _ => {
                        skip.insert(*e);
                    }
                }
            }
        }
        for issue in typed {
            if let (code::CIRCULAR, At::Expr(e)) = (issue.code, &issue.at) {
                self.inc_cover(*e, &mut skip);
            }
        }
        let mut seen = HashSet::new();
        let mut reported = HashSet::new();
        for u in uses {
            // An entity designator of an attribute specification names the
            // type at the place of the specification (LRM 7.2), also when
            // it is the name of an alias of the type (LRM 6.6.1).
            if let (Site::Item(a, d, _), Res::Def(Def::Decl(named))) = (&u.site, &u.res)
                && *a == self.arena
                && matches!(tree.decl(*d).kind, hir::DeclKind::AttributeSpec { .. })
                && let Some(k) = fulls
                    .get_key_value(named)
                    .map(|(k, _)| k)
                    .or_else(|| self.inc_alias_of(named, &fulls))
                && let Some(&(region, pos)) = fulls.get(k)
                && let Some(&(r, p)) = self.table.at.get(d.0 as usize)
                && r == region
                && p < pos
            {
                // Read literally the designator is such a use, but common
                // practice decorates the type as declared (decision 0054).
                self.out.decl_issues.push(super::model::DeclIssue {
                    code: strict::INCOMPLETE_ALIAS,
                    decl: *d,
                    message: format!(
                        "type {} is incomplete here{}: before its full declaration it may only be the designated type of an access type, not an entity designator of an attribute specification (LRM 5.4.2)",
                        k.name,
                        if named == k {
                            String::new()
                        } else {
                            format!(", named through alias {}", named.name)
                        }
                    ),
                });
                continue;
            }
            let (Site::Expr(a, e), Res::Def(Def::Decl(named)), Some(at)) = (&u.site, &u.res, &u.at)
            else {
                continue;
            };
            // The full declaration is in the declarative part of the
            // incomplete one (LRM 5.4.2), so only a name of the same design
            // unit can come before it; other units are not read.
            // A name seen through an instance has a key of the instance,
            // which is none of `fulls`. A name inside the full declaration
            // is name resolution's (DT0213) and resolves to nothing here.
            if *a != self.arena || skip.contains(e) {
                continue;
            }
            // A name of an alias of the type denotes the type too (LRM
            // 6.6.1, 5.4.2).
            let (k, through_alias) = match fulls.get_key_value(named) {
                Some((k, _)) => (k, false),
                None => match self.inc_alias_of(named, &fulls) {
                    Some(k) => (k, true),
                    None => continue,
                },
            };
            let Some(&(region, pos)) = fulls.get(k) else {
                continue;
            };
            if !seen.insert(*e) {
                continue;
            }
            let before = crate::resolve::chain(self.db, self.project, *at)
                .iter()
                .find(|f| f.scope.arena == k.arena && f.scope.region == region)
                .is_some_and(|f| f.pos < pos);
            if before && aliased.contains(e) {
                // Read literally an alias is such a use too, but the type
                // it denotes is complete wherever the alias is used after
                // the full declaration (decision 0033).
                self.deviation(
                    strict::INCOMPLETE_ALIAS,
                    *e,
                    format!(
                        "type {} is incomplete here: before its full declaration it may only be the designated type of an access type, not the name an alias denotes (LRM 5.4.2)",
                        k.name
                    ),
                );
            } else if before {
                reported.insert(*e);
                self.out.issues.push(Issue {
                    related: Vec::new(),
                    code: code::CIRCULAR,
                    expr: *e,
                    message: if through_alias {
                        format!(
                            "type {} is incomplete here, named through alias {}: before its full declaration it may only be the designated type of an access type",
                            k.name, named.name
                        )
                    } else {
                        format!(
                            "type {} is incomplete here: before its full declaration it may only be the designated type of an access type",
                            k.name
                        )
                    },
                });
            }
        }
        if !reported.is_empty() {
            self.inc_quiet(&reported);
        }
    }

    /// Drop the other reports of expression typing at an expression that
    /// holds one of the uses `reported`: the operations of the type are
    /// declared with its full declaration, so an expression of the type
    /// before it fails for the reason reported already.
    /// The expressions that hold one is found from one map of each
    /// expression to the one holding it, built once.
    fn inc_quiet(&mut self, reported: &HashSet<ExprId>) {
        let n = self.src.len();
        let mut parent: Vec<Option<ExprId>> = vec![None; n];
        let mut kids = Vec::new();
        for i in 0..n {
            let x = ExprId(i as u32);
            kids.clear();
            match self.src.expr(x) {
                Expr::Subtype(si) => kids.push(si.mark),
                Expr::Qualified { mark, operand } => {
                    kids.push(*mark);
                    kids.push(*operand);
                }
                other => super::engine::children(other, &mut kids),
            }
            for k in &kids {
                if let Some(p) = parent.get_mut(k.0 as usize) {
                    *p = Some(x);
                }
            }
        }
        let mut holders = HashSet::new();
        for &e in reported {
            let mut at = parent.get(e.0 as usize).copied().flatten();
            while let Some(p) = at {
                if !holders.insert(p) {
                    break;
                }
                at = parent.get(p.0 as usize).copied().flatten();
            }
        }
        self.out.issues.retain(|i| {
            if reported.contains(&i.expr) {
                i.code == code::CIRCULAR
            } else {
                !holders.contains(&i.expr)
            }
        });
    }

    /// Add `e` and the names inside it that typing reported with it: the
    /// type mark of a subtype indication and the prefixes of an attribute.
    fn inc_cover(&self, e: ExprId, skip: &mut HashSet<ExprId>) {
        let mut e = e;
        loop {
            skip.insert(e);
            e = match self.src.expr(e) {
                Expr::Subtype(si) => si.mark,
                Expr::Attribute { prefix, .. } => *prefix,
                _ => return,
            };
        }
    }
}

impl Engine<'_> {
    /// The incomplete type of `fulls` that the declaration `named` denotes
    /// when it is an alias of it, directly or through other aliases.
    fn inc_alias_of<'k>(
        &self,
        named: &DeclKey,
        fulls: &'k HashMap<DeclKey, (hir::RegionId, crate::resolve::Pos)>,
    ) -> Option<&'k DeclKey> {
        if named.instance.is_some() {
            return None;
        }
        let (file, ast, key) = super::split(named.arena);
        let d = table_query(self.db, file, ast, key).find(named)?;
        let alias = |tree: &ItemTree| matches!(tree.decl(d).kind, hir::DeclKind::Alias { .. });
        let is_alias = match named.arena {
            Arena::Unit(u) => alias(&hir::item_tree(self.db, u)),
            Arena::Body(b) => alias(&hir::body(self.db, b).locals),
        };
        if !is_alias {
            return None;
        }
        match crate::ty::decl_type(self.db, self.project, named) {
            crate::ty::DeclTy::Alias(crate::ty::AliasTy::Type { subtype, .. }) => {
                match subtype.base {
                    crate::ty::Ty::Decl(b) => fulls.get_key_value(&b).map(|(k, _)| k),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

impl Engine<'_> {
    /// The types declared by incomplete type declarations of this arena and
    /// of the arenas around it in its design unit, with the lookup region
    /// and position of their full declarations. A full declaration is in
    /// the declarative part of its incomplete one (LRM 5.4.2), so only a
    /// name of the same design unit, here or in a body nested there, can
    /// come before it. Read from the incomplete declarations each arena's
    /// index lists, so a unit without one costs a lookup per arena.
    fn inc_visible(&self) -> HashMap<DeclKey, (hir::RegionId, crate::resolve::Pos)> {
        let mut out = HashMap::new();
        let mut arena = Some(self.arena);
        while let Some(a) = arena {
            let (file, unit_ast, key) = super::split(a);
            let index = crate::ty::arena_index_query(self.db, self.project, file, unit_ast, key);
            let mut keys = index.incompletes().peekable();
            if keys.peek().is_some() {
                let table = table_query(self.db, file, unit_ast, key);
                for k in keys {
                    self.db.note_steps("incomplete type check", 1);
                    if let Some(full) = table.find(k)
                        && let Some(at) = table.at.get(full.0 as usize)
                    {
                        out.insert(k.clone(), *at);
                    }
                }
            }
            arena = match a {
                Arena::Unit(_) => None,
                Arena::Body(b) => Some(
                    hir::body_scope(self.db, b)
                        .parent
                        .map_or(Arena::Unit(a.unit()), Arena::Body),
                ),
            };
        }
        out
    }
}
