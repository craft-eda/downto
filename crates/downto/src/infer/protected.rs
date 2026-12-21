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
use super::model::{DeclIssue, Fact};
use super::stmt::Tree;
use crate::hir::{
    DeclId, DeclKind, Expr, ExprId, ItemTree, ObjectClass, Owner as RegionOwner, Purity, RegionId,
    TypeKind as HirTypeKind,
};
use crate::resolve::{Container, Def, Res};
use crate::ty::{self, Class, DeclTy, Ty, TypeKind};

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

/// What a type is in the rules of protected types: of an access or file
/// type, or a composite with an access subelement.
#[derive(Clone, Copy)]
pub(super) enum Forbidden {
    Access,
    File,
    AccessElement,
}

impl Engine<'_> {
    /// The rules of protected type declarations and of objects of
    /// protected types, over the declarations of an arena (LRM 5.6.2,
    /// 6.4.2.4).
    pub(super) fn prot_rules(&mut self, tree: &ItemTree, types: &[DeclTy]) {
        for (i, decl) in tree.decls.iter().enumerate() {
            let d = DeclId(i as u32);
            match &decl.kind {
                DeclKind::Subprogram {
                    function, purity, ..
                } => {
                    let region = tree.region_of_decl(d);
                    let method = matches!(
                        tree.region(region).owner,
                        RegionOwner::Decl(owner) if matches!(
                            tree.decl(owner).kind,
                            DeclKind::Type(HirTypeKind::Protected)
                        )
                    );
                    if !method {
                        if *function && *purity != Some(Purity::Impure) {
                            self.acc_pure_result(types, d);
                        }
                        continue;
                    }
                    let RegionOwner::Decl(owner) = tree.region(region).owner else {
                        continue;
                    };
                    if !matches!(
                        tree.decl(owner).kind,
                        DeclKind::Type(HirTypeKind::Protected)
                    ) {
                        continue;
                    }
                    self.prot_method(tree, types, d, *function);
                }
                DeclKind::Variable { .. } => {
                    let Some(s) = types.get(i).and_then(|t| t.subtype()).cloned() else {
                        continue;
                    };
                    if self.class(&s.base) == Some(Class::Protected)
                        && self.prot_within_body_of(tree, tree.region_of_decl(d), &s.base)
                    {
                        let ty = self.ty_name(&s.base);
                        self.out.decl_issues.push(DeclIssue {
                            code: code::PROTECTED,
                            decl: d,
                            message: format!(
                                "a variable inside the body of protected type {ty} cannot be of that type (LRM 6.4.2.4)"
                            ),
                        });
                    }
                }
                _ => {}
            }
        }
    }

    /// The parameters and result of a method (LRM 5.6.2). A constant or
    /// signal parameter of an access or file type is an object class
    /// error the type stage reports.
    fn prot_method(&mut self, tree: &ItemTree, types: &[DeclTy], d: DeclId, function: bool) {
        for p in tree.parameters(d) {
            let DeclKind::InterfaceObject { class, .. } = tree.decl(p).kind else {
                continue;
            };
            if !matches!(class, ObjectClass::Variable | ObjectClass::File) {
                continue;
            }
            let Some(s) = types.get(p.0 as usize).and_then(|t| t.subtype()).cloned() else {
                continue;
            };
            if let Some(f) = self.prot_forbidden(&s.base) {
                let ty = self.ty_name(&s.base);
                let what = match f {
                    Forbidden::Access => format!("of access type {ty}"),
                    Forbidden::File => format!("of file type {ty}"),
                    Forbidden::AccessElement => {
                        format!("of type {ty}, which has an access subelement")
                    }
                };
                self.out.decl_issues.push(DeclIssue {
                    code: code::PROTECTED,
                    decl: p,
                    message: format!(
                        "a parameter of a method of a protected type cannot be {what} (LRM 5.6.2)"
                    ),
                });
            }
        }
        if !function {
            return;
        }
        let Some(DeclTy::Subprogram(profile)) = types.get(d.0 as usize) else {
            return;
        };
        let Some(r) = profile.result.clone() else {
            return;
        };
        if let Some(f @ (Forbidden::Access | Forbidden::AccessElement)) =
            self.prot_forbidden(&r.base)
        {
            let ty = self.ty_name(&r.base);
            let what = match f {
                Forbidden::Access => format!("access type {ty}"),
                _ => format!("type {ty}, which has an access subelement"),
            };
            self.out.decl_issues.push(DeclIssue {
                code: code::PROTECTED,
                decl: d,
                message: format!(
                    "a function method of a protected type cannot return a value of {what} (LRM 5.6.2)"
                ),
            });
        }
    }

    /// Whether `t` is of a kind a method may not take (LRM 5.6.2).
    pub(super) fn prot_forbidden(&mut self, t: &Ty) -> Option<Forbidden> {
        if let Some(f) = self.forbidden.get(t) {
            return *f;
        }
        let f = match self.class(t) {
            None => None,
            Some(Class::Access) => Some(Forbidden::Access),
            Some(Class::File) => Some(Forbidden::File),
            Some(_) => self
                .prot_has_access(t, 0)
                .then_some(Forbidden::AccessElement),
        };
        self.forbidden.insert(t.clone(), f);
        f
    }

    /// Whether a composite type has a subelement of an access type.
    fn prot_has_access(&mut self, t: &Ty, depth: u32) -> bool {
        self.db.note_steps("access subelement walk", 1);
        if depth > 32 {
            return false;
        }
        let Some(def) = self.shared_def(t) else {
            return false;
        };
        let parts: Vec<&Ty> = match &def.kind {
            TypeKind::Array { element, .. } => vec![&element.base],
            TypeKind::Record { fields } => fields.iter().map(|(_, s)| &s.base).collect(),
            _ => return false,
        };
        parts
            .iter()
            .any(|p| self.class(p) == Some(Class::Access) || self.prot_has_access(p, depth + 1))
    }

    /// Whether `region` of this arena lies, directly or through enclosing
    /// bodies, within the body of protected type `t`.
    fn prot_within_body_of(&mut self, tree: &ItemTree, region: RegionId, t: &Ty) -> bool {
        let Ty::Decl(want) = t else { return false };
        let mut arena = self.arena;
        let mut region = region;
        let mut owned: Option<Tree> = None;
        for _ in 0..64 {
            let tr: &ItemTree = match &owned {
                Some(t) => t,
                None => tree,
            };
            let (file, ast, key) = super::split(arena);
            let table = crate::resolve::table_query(self.db, file, ast, key);
            let mut r = Some(region);
            let mut bodies = Vec::new();
            for _ in 0..256 {
                let Some(id) = r else { break };
                let reg = tr.region(id);
                if let RegionOwner::Decl(b) = reg.owner
                    && matches!(tr.decl(b).kind, DeclKind::Type(HirTypeKind::ProtectedBody))
                    && let Some(k) = table.key(b)
                {
                    bodies.push(k.clone());
                }
                r = reg.parent;
            }
            if !bodies.is_empty() {
                let narrowed = ty::narrowed(self.db, self.project, arena);
                if narrowed
                    .specs
                    .iter()
                    .any(|(body, spec)| bodies.contains(body) && spec == want)
                {
                    return true;
                }
            }
            match crate::resolve::body_parent(self.db, arena) {
                Some((a, r)) => {
                    arena = a;
                    region = r;
                    owned = Some(super::stmt::arena_tree(self.db, a));
                }
                None => return false,
            }
        }
        false
    }

    /// An initial value of a variable, or a default of an interface
    /// object, of a protected type: neither may have one (LRM 6.4.2.4,
    /// 6.5.2). Reports it and returns true, so the expression is not
    /// typed against the protected type.
    pub(super) fn prot_init(&mut self, d: DeclId, init: ExprId, t: &DeclTy) -> bool {
        let Some(s) = t.subtype() else { return false };
        if self.class(&s.base) != Some(Class::Protected) {
            return false;
        }
        let ty = self.ty_name(&s.base);
        let kind = &super::stmt::arena_tree(self.db, self.arena)
            .decl(d)
            .kind
            .clone();
        let message = match kind {
            DeclKind::Variable { .. } => format!(
                "a variable of protected type {ty} cannot have an initial value (LRM 6.4.2.4)"
            ),
            DeclKind::InterfaceObject { .. } => format!(
                "an interface object of protected type {ty} cannot have a default expression (LRM 6.5.2)"
            ),
            _ => return false,
        };
        self.check(init, &Want::Unknown);
        self.issue(code::PROTECTED, init, message);
        true
    }
}
