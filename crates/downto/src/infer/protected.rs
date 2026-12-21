//! Method calls of protected types (LRM 1076-2008 5.6.2, 8.3).
//!
//! A suffix selected from a prefix that can be an object of a protected
//! type names a method of that type: a subprogram declared immediately in
//! the protected type declaration. That is then the only interpretation of
//! the selected name (LRM 8.3), so a suffix that names no method, such as a
//! variable of the protected type body, is an error. The methods take part
//! in overload resolution like any other subprogram, and the prefix is
//! typed as the object of the protected type once a method is chosen.
use super::code;
use super::engine::{Engine, Meaning, Want};
use super::model::Fact;
use crate::hir::{Expr, ExprId};
use crate::resolve::{Container, Def, Res};
use crate::ty::{self, Class, DeclTy, Ty};

impl Engine<'_> {
    /// What the selected name `e` denotes when its prefix can be an object
    /// of a protected type: the methods of that name, or, when there is
    /// none, an error reported here. None when no interpretation of the
    /// prefix is a protected object, or the prefix is not known.
    pub(super) fn prot_meaning(&mut self, e: ExprId) -> Option<Meaning> {
        let Expr::Selected {
            prefix,
            suffix: Some(name),
            all: false,
        } = self.expr(e)
        else {
            return None;
        };
        let p = self.cands(prefix);
        if p.any {
            return None;
        }
        let protected: Vec<Ty> = p
            .tys
            .iter()
            .filter(|t| self.class(t) == Some(Class::Protected))
            .cloned()
            .collect();
        if protected.is_empty() {
            return None;
        }
        let mut defs = Vec::new();
        for t in &protected {
            let Ty::Decl(k) = t else { continue };
            let found = crate::resolve::exported_query(
                self.db,
                self.project,
                Container::Decl(k.clone()),
                None,
                name.clone(),
            );
            for d in found.iter() {
                if let Def::Decl(m) = d
                    && matches!(
                        ty::decl_type(self.db, self.project, m),
                        DeclTy::Subprogram(_) | DeclTy::Untyped(_)
                    )
                    && !defs.contains(d)
                {
                    defs.push(d.clone());
                }
            }
        }
        if defs.is_empty() {
            let ty = protected
                .iter()
                .map(|t| self.ty_name(t))
                .collect::<Vec<_>>()
                .join(" or ");
            self.issue(
                code::METHOD,
                e,
                format!(
                    "protected type {ty} has no method {name}: only the subprograms its declaration declares can be selected from an object of it (LRM 8.3)"
                ),
            );
            return Some(Meaning::Unknown(None));
        }
        let (list, _) = self.expand(&defs, &name);
        let (list, partial) = self.callees(&list);
        if let [t] = protected.as_slice() {
            self.prot_prefixes.insert(e, (prefix, t.clone()));
        }
        Some(Meaning::Callees { list, partial })
    }

    /// Type the object a method was selected from, once the call of the
    /// method, `e` or the name `e` applies, has been typed.
    pub(super) fn prot_prefix(&mut self, e: ExprId) {
        let selected = match self.expr(e) {
            Expr::Apply { prefix, .. } if self.prot_prefixes.contains_key(&prefix) => prefix,
            _ if self.prot_prefixes.contains_key(&e) => e,
            _ => return,
        };
        let Some((object, t)) = self.prot_prefixes.get(&selected).cloned() else {
            return;
        };
        if matches!(self.out.facts.get(object.0 as usize), Some(Fact::None)) {
            self.check(object, &Want::Ty(t));
        }
    }
}

impl Engine<'_> {
    /// Whether `e` is a method selected from an object that is declared
    /// outside the subprogram `owner`, which a pure function may not
    /// reference (LRM 4.3).
    pub(super) fn prot_outside(&self, e: ExprId, owner: &super::stmt::Owner) -> bool {
        let Some((object, _)) = self.prot_prefixes.get(&e) else {
            return false;
        };
        match self.res.get(object) {
            Some(Res::Def(Def::Decl(k))) => k.arena != self.arena && !owner.params.contains(k),
            _ => false,
        }
    }
}
