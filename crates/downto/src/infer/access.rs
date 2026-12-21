//! Rules of access types that typing checks outside allocators and
//! dereferences (LRM 1076-2008 4.2.1, 8.3).
use super::code;
use super::engine::{Engine, Meaning};
use super::model::DeclIssue;
use super::protected::Forbidden;
use crate::hir::{DeclId, Expr, ExprId};
use crate::ty::DeclTy;

impl Engine<'_> {
    /// A pure function whose result subtype is of an access type or has a
    /// subelement of one (LRM 4.2.1). A subprogram body that completes a
    /// declaration is not reported again.
    #[inline(never)]
    pub(super) fn acc_pure_result(&mut self, types: &[DeclTy], d: DeclId) {
        let Some(DeclTy::Subprogram(profile)) = types.get(d.0 as usize) else {
            return;
        };
        let Some(r) = profile.result.as_ref() else {
            return;
        };
        let what = match self.prot_forbidden(&r.base) {
            Some(Forbidden::Access) => format!("access type {}", self.ty_name(&r.base)),
            Some(Forbidden::AccessElement) => format!(
                "type {}, which has an access subelement",
                self.ty_name(&r.base)
            ),
            _ => return,
        };
        if let Some(k) = self.table.key(d).cloned() {
            let narrowed = crate::ty::narrowed(self.db, self.project, self.arena);
            if narrowed.specs.iter().any(|(body, _)| *body == k) {
                return;
            }
        }
        self.out.decl_issues.push(DeclIssue {
            code: code::PURE_ACCESS,
            decl: d,
            message: format!(
                "a pure function cannot return a value of {what}: declare it impure (LRM 4.2.1)"
            ),
        });
    }

    /// The name of the prefix of `.all` when it is a type or subtype mark,
    /// which denotes no access value (LRM 8.3).
    pub(super) fn acc_mark_prefix(&mut self, prefix: ExprId) -> Option<String> {
        if !matches!(&*self.meaning(prefix), Meaning::Type(_)) {
            return None;
        }
        Some(match self.expr(prefix) {
            Expr::Name(n)
            | Expr::Selected {
                suffix: Some(n), ..
            } => n.to_string(),
            _ => "the prefix".to_string(),
        })
    }
}
