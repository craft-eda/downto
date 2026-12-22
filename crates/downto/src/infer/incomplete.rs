//! Names of a type declared by an incomplete type declaration used before
//! the end of its full declaration (LRM 1076-2008 5.4.2).

use super::engine::Engine;
use super::model::Issue;
use crate::base::strict;
use crate::hir::{self, DeclData, DeclId, DeclKind, Expr, ExprId, ItemTree, TypeDef, TypeKind};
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
        let mut fulls: HashMap<DeclKey, Option<(hir::RegionId, crate::resolve::Pos)>> =
            HashMap::new();
        let mut seen = HashSet::new();
        let mut reported = HashSet::new();
        for u in uses {
            let (Site::Expr(a, e), Res::Def(Def::Decl(k)), Some(at)) = (&u.site, &u.res, &u.at)
            else {
                continue;
            };
            // The full declaration is in the declarative part of the
            // incomplete one (LRM 5.4.2), so only a name of the same design
            // unit can come before it; other units are not read.
            if *a != self.arena
                || k.instance.is_some()
                || k.arena.unit() != self.arena.unit()
                || skip.contains(e)
                || !seen.insert(*e)
            {
                continue;
            }
            let full = *fulls
                .entry(k.clone())
                .or_insert_with(|| inc_full(self.db, k));
            let Some((region, pos)) = full else {
                continue;
            };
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
                    code: code::CIRCULAR,
                    expr: *e,
                    message: format!(
                        "type {} is incomplete here: before its full declaration it may only be the designated type of an access type",
                        k.name
                    ),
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
    fn inc_quiet(&mut self, reported: &HashSet<ExprId>) {
        let issues = std::mem::take(&mut self.out.issues);
        let kept = issues
            .into_iter()
            .filter(|i| {
                (i.code == code::CIRCULAR && reported.contains(&i.expr))
                    || !self.inc_holds(i.expr, reported)
            })
            .collect();
        self.out.issues = kept;
    }

    /// Whether expression `e` is or holds one of `uses`.
    fn inc_holds(&self, e: ExprId, uses: &HashSet<ExprId>) -> bool {
        let mut stack = vec![e];
        let mut guard = 0usize;
        while let Some(x) = stack.pop() {
            guard += 1;
            if uses.contains(&x) {
                return true;
            }
            if guard > 100_000 {
                break;
            }
            match self.src.expr(x) {
                Expr::Subtype(si) => stack.push(si.mark),
                Expr::Qualified { mark, operand } => {
                    stack.push(*mark);
                    stack.push(*operand);
                }
                other => super::engine::children(other, &mut stack),
            }
        }
        false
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

/// The lookup region and position of the full declaration of `k`, when `k`
/// is a type declared by an incomplete type declaration of its arena.
fn inc_full(db: &dyn crate::db::Db, k: &DeclKey) -> Option<(hir::RegionId, crate::resolve::Pos)> {
    let (file, unit_ast, key) = super::split(k.arena);
    let table = table_query(db, file, unit_ast, key);
    let incomplete = |tree: &ItemTree| {
        tree.decls.iter().enumerate().any(|(i, d)| {
            matches!(d.kind, DeclKind::Type(TypeKind::Incomplete))
                && table.key(DeclId(i as u32)) == Some(k)
        })
    };
    let declared = match k.arena {
        Arena::Unit(u) => incomplete(&hir::item_tree(db, u)),
        Arena::Body(b) => incomplete(&hir::body(db, b).locals),
    };
    if !declared {
        return None;
    }
    let full = table.find(k)?;
    table.at.get(full.0 as usize).copied()
}
