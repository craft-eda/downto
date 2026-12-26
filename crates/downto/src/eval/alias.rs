//! The bounds of the scalar subtype indication of an object alias (LRM
//! 6.6.2): they and the direction must be those of the subtype of the
//! object.
//!
//! [`alias_issues`] compares what analysis knows, once for each alias, in
//! subprograms and generate statements too, which [`super::arena_values`]
//! leaves to elaboration. What depends on a generic is compared where an
//! instance is elaborated, and what depends on a parameter where a call is
//! executed.
use super::direct::Ev;
use super::instance::same_ty;
use super::ops::{Fault, code};
use super::{Issue, Severity, Stop, Sub, arena_values, join};
use crate::db::{Db, Project, SourceFile};
use crate::hir::{BodyKey, DeclData, DeclId, DeclKind, Expr, ExprId};
use crate::index::FileAstId;
use crate::resolve::{Arena, table_query};
use crate::ty::{self, AliasTy, DeclTy};
use std::sync::Arc;

/// The aliases of `arena` whose bounds or direction are known to differ
/// from those of their object.
pub(crate) fn alias_issues(db: &dyn Db, project: Project, arena: Arena) -> Arc<Vec<Issue>> {
    let (file, ast, key) = crate::infer::split(arena);
    alias_issues_query(db, project, file, ast, key)
}

#[salsa::tracked(returns(clone))]
pub(crate) fn alias_issues_query(
    db: &dyn Db,
    project: Project,
    file: SourceFile,
    unit_ast: FileAstId,
    key: Option<BodyKey>,
) -> Arc<Vec<Issue>> {
    db.note_execution("alias_issues");
    let arena = join(file, unit_ast, key);
    let found: Vec<DeclId> = {
        let of = |tree: &crate::hir::ItemTree| {
            tree.decls
                .iter()
                .enumerate()
                .filter(|(_, d)| {
                    matches!(
                        d.kind,
                        DeclKind::Alias {
                            subtype: true,
                            signature: false
                        }
                    )
                })
                .map(|(i, _)| DeclId(i as u32))
                .collect()
        };
        match arena {
            Arena::Unit(u) => of(&crate::hir::item_tree(db, u)),
            Arena::Body(b) => of(&crate::hir::body(db, b).locals),
        }
    };
    if found.is_empty() {
        return Arc::default();
    }
    let table = table_query(db, file, unit_ast, key);
    let mut ev: Option<Ev<'_>> = None;
    let mut out = Vec::new();
    for d in found {
        // Most aliases with a subtype indication are of arrays.
        let scalar = table.key(d).is_some_and(|k| {
            matches!(ty::decl_type(db, project, k), DeclTy::Alias(AliasTy::Object(s))
                if ty::type_def(db, project, &s.base).is_some_and(|t| t.class().is_scalar()))
        });
        if !scalar {
            continue;
        }
        let ev = ev.get_or_insert_with(|| {
            Ev::opened(db, project, arena, arena_values(db, project, arena))
        });
        if let Some(DeclData::Alias {
            subtype: Some(s),
            target,
            ..
        }) = ev.decl_data(d)
            && let Some(view) = ev.quiet_indication(s)
            && let Some(issue) = ev.alias_mismatch(s, &view, target)
        {
            out.push(issue);
        }
    }
    Arc::new(out)
}

impl Ev<'_> {
    /// Report the alias of `target` where the subtype `view` that this
    /// elaboration gives its subtype indication `s` differs, unless analysis
    /// has.
    pub(super) fn elaborated_alias(&mut self, s: ExprId, view: &Sub, target: ExprId) {
        if let Some(issue) = self.unreported_mismatch(s, view, target)
            && !self.issues.contains(&issue)
        {
            self.issues.push(issue);
        }
    }

    /// Stop the call under way at an alias whose bounds, as this call gives
    /// them, differ, unless analysis has reported it.
    pub(super) fn executed_alias(
        &mut self,
        s: ExprId,
        view: &Sub,
        target: ExprId,
    ) -> Result<(), Stop> {
        match self.unreported_mismatch(s, view, target) {
            Some(i) => self.fail(s, Fault::new(i.code, i.message)),
            None => Ok(()),
        }
    }

    fn unreported_mismatch(&mut self, s: ExprId, view: &Sub, target: ExprId) -> Option<Issue> {
        let issue = self.alias_mismatch(s, view, target)?;
        let known = alias_issues(self.db, self.project, self.arena());
        (!known.iter().any(|i| i.expr == s)).then_some(issue)
    }

    /// The subtype `s` has here, where known. Its faults are reported where
    /// the alias is evaluated.
    pub(super) fn quiet_indication(&mut self, s: ExprId) -> Option<Sub> {
        let kept = self.issues.len();
        let view = self.indication(s);
        self.issues.truncate(kept);
        view.ok()
    }

    /// How the scalar subtype `view` of the indication `s` of an alias of
    /// `target` differs from the subtype of the object, where that is known.
    fn alias_mismatch(&mut self, s: ExprId, view: &Sub, target: ExprId) -> Option<Issue> {
        let Sub::Scalar(v) = view else {
            return None;
        };
        let kept = self.issues.len();
        let object = self.aliased_sub(target);
        self.issues.truncate(kept);
        let Some(Sub::Scalar(o)) = object else {
            return None;
        };
        if v.range == o.range || !same_ty(&v.ty, &o.ty) {
            return None;
        }
        let ours = self.show_range(&v.range, &v.ty).ok()?;
        let theirs = self.show_range(&o.range, &o.ty).ok()?;
        Some(Issue {
            code: code::ALIAS_VIEW,
            severity: Severity::Error,
            expr: s,
            message: format!(
                "the subtype of this alias has the range {ours}, but its object has the range \
                 {theirs}: the bounds and direction must be the same (LRM 6.6.2)"
            ),
            related: None,
        })
    }

    /// The subtype of the object `target` names; for a constant without a
    /// known value, as a deferred one, that of its declaration.
    fn aliased_sub(&mut self, target: ExprId) -> Option<Sub> {
        if let Ok(Some(s)) = self.name_sub(target) {
            return Some(s);
        }
        if !matches!(self.expr(target), Expr::Name(_) | Expr::Selected { .. }) {
            return None;
        }
        let k = self.decl_of(target)?;
        if k.instance.is_some() || k.arena != self.arena() {
            return None;
        }
        let d = self.root_table_find(&k)?;
        match self.decl_data(d)? {
            DeclData::Object { subtype, .. } => self.indication(subtype).ok(),
            _ => None,
        }
    }
}
