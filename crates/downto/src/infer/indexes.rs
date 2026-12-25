//! The index subtypes of constrained array type definitions whose discrete
//! ranges only expression typing can type, such as `0 to g.lines - 1`
//! with a record element in a bound (LRM 5.3.2.2): the type stage leaves
//! them open, typing the declaration finds their type, and indexed names
//! and slices of the array type then use it.
use super::code;
use super::engine::Engine;
use crate::hir::{DeclId, ExprId};
use crate::ty::{Subtype, Ty, TypeDef, TypeKind};

impl Engine<'_> {
    /// `d`, the definition of `t`, with the index subtypes the type stage
    /// left open filled in from the typing of its declaration.
    pub(super) fn idx_fill(&mut self, t: &Ty, mut d: TypeDef) -> TypeDef {
        let TypeKind::Array { indices, .. } = &mut d.kind else {
            return d;
        };
        if indices.iter().all(|i| i.subtype.is_some()) {
            return d;
        }
        // Through an instance, the index types belong to the typing of
        // the uninstantiated unit and are not substituted here.
        let Ty::Decl(k) = t else { return d };
        if k.instance.is_some() {
            return d;
        }
        let found = if k.arena == self.arena {
            self.idx_local.get(k).cloned().unwrap_or_default()
        } else {
            let inferred = super::infer_arena(self.db, self.project, k.arena);
            let (file, ast, key) = super::split(k.arena);
            let Some(decl) = crate::resolve::table_query(self.db, file, ast, key).find(k) else {
                return d;
            };
            inferred
                .index_types
                .iter()
                .filter(|(x, _, _)| *x == decl)
                .map(|(_, n, t)| (*n, t.clone()))
                .collect()
        };
        for (n, ty) in found {
            if let Some(i) = indices.get_mut(n as usize)
                && i.subtype.is_none()
            {
                i.subtype = Some(Subtype::of(ty));
            }
        }
        d
    }

    /// Record the type typing found for index `n` of the array type
    /// declared by `d`, when the type stage left it open.
    pub(super) fn idx_found(&mut self, d: DeclId, n: u32, ty: Ty) {
        self.out.index_types.push((d, n, ty.clone()));
        if let Some(k) = self.table.key(d).cloned() {
            self.idx_local.entry(k.clone()).or_default().push((n, ty));
            self.forget_def(&Ty::Decl(k));
        }
    }
}

impl Engine<'_> {
    /// Report range `e` when its bounds fit more than one type and nothing
    /// else gives it one (LRM 5.3.2.2, 12.5).
    #[inline(never)]
    pub(super) fn idx_ambiguous(&mut self, e: ExprId, left: ExprId, right: ExprId) {
        let (l, r) = (self.cands(left), self.cands(right));
        if l.any || r.any {
            return;
        }
        let mut options: Vec<Ty> = Vec::new();
        let types: super::engine::Tys = l.tys.iter().chain(r.tys.iter()).cloned().collect();
        for t in types.iter() {
            if self.accepts(&l, t) && self.accepts(&r, t) {
                options.push(t.clone());
            }
        }
        if options.len() < 2 {
            return;
        }
        let names: Vec<String> = options.iter().map(|t| self.ty_name(t)).collect();
        self.issue(
            code::AMBIGUOUS,
            e,
            format!(
                "the bounds of this range fit more than one type ({}): a discrete range must have one (LRM 5.3.2.2)",
                names.join(", ")
            ),
        );
    }
}
