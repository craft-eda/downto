//! The predefined operations a type declaration implicitly declares,
//! immediately after it (LRM 2008 5.2.6, 5.3.2.4, 5.4.3, 5.5.2, 9.2 and the
//! implicit declarations listed with STD.STANDARD in 16.3).
//!
//! The set depends on the class of the type and, for arrays, on the class
//! of the element type; BIT, BOOLEAN, STD_ULOGIC, TIME, REAL and
//! BIT_VECTOR add operations of their own. Those are language items, found
//! by declaration ([`super::lang`]).
use super::arena::type_def;
use super::lang::{Lang, LangItems, lang_items_query};
use super::model::*;
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{Mode, ObjectClass};
use std::sync::Arc;

/// Something that knows the definitions of types.
pub(crate) trait Defs {
    fn def(&mut self, ty: &Ty) -> Option<TypeDef>;
}

struct Queries<'a> {
    db: &'a dyn Db,
    project: Project,
}

impl Defs for Queries<'_> {
    fn def(&mut self, ty: &Ty) -> Option<TypeDef> {
        type_def(self.db, self.project, ty)
    }
}

/// The predefined operations of a type, in declaration order.
pub fn implicit_ops(db: &dyn Db, project: Project, ty: &Ty) -> Arc<[ImplicitOp]> {
    implicit_ops_query(db, project, ty.clone())
}

#[salsa::tracked(returns(clone))]
pub fn implicit_ops_query(db: &dyn Db, project: Project, ty: Ty) -> Arc<[ImplicitOp]> {
    db.note_execution("implicit_ops");
    let lang = lang_items_query(db, project);
    let mut q = Queries { db, project };
    ops(&mut q, &lang, &ty).into()
}

/// The profile of a predefined operation, as of a declared subprogram.
pub fn op_profile(op: &ImplicitOp) -> Profile {
    Profile {
        function: op.result.is_some(),
        params: op
            .params
            .iter()
            .map(|p| Param {
                name: Some(Name::new(p.name)),
                class: p.class,
                mode: p.mode,
                subtype: Subtype::of(p.ty.clone()),
            })
            .collect(),
        result: op.result.clone().map(Subtype::of),
    }
}

struct Out {
    ops: Vec<ImplicitOp>,
}

impl Out {
    fn func(&mut self, name: &str, params: &[(&'static str, &Ty)], result: &Ty) {
        self.ops.push(ImplicitOp {
            name: Name::new(name),
            params: params
                .iter()
                .map(|(n, t)| OpParam {
                    name: n,
                    class: ObjectClass::Constant,
                    mode: Mode::In,
                    ty: (*t).clone(),
                })
                .collect(),
            result: Some(result.clone()),
        });
    }
    fn binary(&mut self, names: &[&str], l: &Ty, r: &Ty, result: &Ty) {
        for n in names {
            self.func(n, &[("l", l), ("r", r)], result);
        }
    }
    fn unary(&mut self, names: &[&str], operand: &Ty, result: &Ty) {
        for n in names {
            self.func(n, &[("l", operand)], result);
        }
    }
    fn procedure(&mut self, name: &str, params: Vec<OpParam>) {
        self.ops.push(ImplicitOp {
            name: Name::new(name),
            params,
            result: None,
        });
    }
}

const EQUALITY: &[&str] = &["\"=\"", "\"/=\""];
const ORDERING: &[&str] = &["\"<\"", "\"<=\"", "\">\"", "\">=\""];
const LOGICAL: &[&str] = &[
    "\"and\"", "\"or\"", "\"nand\"", "\"nor\"", "\"xor\"", "\"xnor\"",
];
const SHIFT: &[&str] = &[
    "\"sll\"", "\"srl\"", "\"sla\"", "\"sra\"", "\"rol\"", "\"ror\"",
];
const MATCHING_EQUALITY: &[&str] = &["\"?=\"", "\"?/=\""];
const MATCHING_ORDERING: &[&str] = &["\"?<\"", "\"?<=\"", "\"?>\"", "\"?>=\""];

fn lang_ty(lang: &LangItems, item: Lang) -> Ty {
    lang.key(item).map_or(Ty::Error, |k| Ty::Decl(k.clone()))
}

fn param(name: &'static str, class: ObjectClass, mode: Mode, ty: &Ty) -> OpParam {
    OpParam {
        name,
        class,
        mode,
        ty: ty.clone(),
    }
}

/// The predefined operations of `ty`.
pub(crate) fn ops(defs: &mut dyn Defs, lang: &LangItems, ty: &Ty) -> Vec<ImplicitOp> {
    let mut out = Out { ops: Vec::new() };
    let boolean = lang_ty(lang, Lang::Boolean);
    let integer = lang_ty(lang, Lang::Integer);
    let real = lang_ty(lang, Lang::Real);
    let string = lang_ty(lang, Lang::String);
    let t = ty;
    match ty {
        Ty::UniversalInteger | Ty::UniversalReal => {
            out.binary(EQUALITY, t, t, &boolean);
            out.binary(ORDERING, t, t, &boolean);
            out.binary(&["\"+\"", "\"-\"", "\"*\"", "\"/\""], t, t, t);
            if *ty == Ty::UniversalInteger {
                out.binary(&["\"mod\"", "\"rem\""], t, t, t);
            }
            out.unary(&["\"+\"", "\"-\"", "\"abs\""], t, t);
            out.binary(&["\"**\""], t, &integer, t);
            if *ty == Ty::UniversalReal {
                // LRM 9.2.7: the mixed universal operations.
                let ui = Ty::UniversalInteger;
                out.binary(&["\"*\""], t, &ui, t);
                out.binary(&["\"*\""], &ui, t, t);
                out.binary(&["\"/\""], t, &ui, t);
            }
            return out.ops;
        }
        Ty::Error => return out.ops,
        Ty::Decl(_) => {}
    }
    let Some(def) = defs.def(ty) else {
        return out.ops;
    };
    let is = |item: Lang| def.lang == Some(item);
    match &def.kind {
        TypeKind::Enumeration { .. } => {
            scalar(&mut out, t, &boolean, &string);
            if is(Lang::Boolean) || is(Lang::Bit) {
                out.binary(LOGICAL, t, t, t);
                out.unary(&["\"not\""], t, t);
            }
            if is(Lang::Bit) || is(Lang::StdUlogic) {
                out.binary(MATCHING_EQUALITY, t, t, t);
                out.binary(MATCHING_ORDERING, t, t, t);
            }
            if is(Lang::Bit) {
                out.unary(&["\"??\""], t, &boolean);
            }
            if is(Lang::Boolean) || is(Lang::Bit) {
                for n in ["rising_edge", "falling_edge"] {
                    out.ops.push(ImplicitOp {
                        name: Name::new(n),
                        params: vec![param("s", ObjectClass::Signal, Mode::In, t)],
                        result: Some(boolean.clone()),
                    });
                }
            }
        }
        TypeKind::Integer | TypeKind::Floating | TypeKind::Physical { .. } => {
            scalar(&mut out, t, &boolean, &string);
            out.binary(&["\"+\"", "\"-\""], t, t, t);
            out.unary(&["\"+\"", "\"-\"", "\"abs\""], t, t);
            match &def.kind {
                TypeKind::Integer => {
                    out.binary(&["\"*\"", "\"/\"", "\"mod\"", "\"rem\""], t, t, t);
                    out.binary(&["\"**\""], t, &integer, t);
                }
                TypeKind::Floating => {
                    out.binary(&["\"*\"", "\"/\""], t, t, t);
                    out.binary(&["\"**\""], t, &integer, t);
                    if is(Lang::Real) {
                        let natural = integer.clone();
                        out.func("to_string", &[("value", t), ("digits", &natural)], &string);
                        out.func("to_string", &[("value", t), ("format", &string)], &string);
                    }
                }
                _ => {
                    out.binary(&["\"*\""], t, &integer, t);
                    out.binary(&["\"*\""], t, &real, t);
                    out.binary(&["\"*\""], &integer, t, t);
                    out.binary(&["\"*\""], &real, t, t);
                    out.binary(&["\"/\""], t, &integer, t);
                    out.binary(&["\"/\""], t, &real, t);
                    out.binary(&["\"/\""], t, t, &Ty::UniversalInteger);
                    out.binary(&["\"mod\"", "\"rem\""], t, t, t);
                    if is(Lang::Time) {
                        out.func("to_string", &[("value", t), ("unit", t)], &string);
                    }
                }
            }
        }
        TypeKind::Array {
            indices, element, ..
        } => {
            out.binary(EQUALITY, t, t, &boolean);
            if indices.len() == 1 {
                let e = &element.base;
                let edef = defs.def(e);
                let eclass = edef.as_ref().map(TypeDef::class);
                let elang = edef.as_ref().and_then(|d| d.lang);
                let discrete = eclass.is_some_and(Class::is_discrete);
                if discrete {
                    out.binary(ORDERING, t, t, &boolean);
                }
                out.binary(&["\"&\""], t, t, t);
                out.binary(&["\"&\""], t, e, t);
                out.binary(&["\"&\""], e, t, t);
                out.binary(&["\"&\""], e, e, t);
                if discrete {
                    out.binary(&["minimum", "maximum"], t, t, t);
                }
                if eclass.is_some_and(Class::is_scalar) {
                    out.unary(&["minimum", "maximum"], t, e);
                }
                if matches!(elang, Some(Lang::Bit | Lang::Boolean)) {
                    out.binary(LOGICAL, t, t, t);
                    out.binary(LOGICAL, t, e, t);
                    out.binary(LOGICAL, e, t, t);
                    out.unary(&["\"not\""], t, t);
                    out.unary(LOGICAL, t, e);
                    out.binary(SHIFT, t, &integer, t);
                }
                if matches!(elang, Some(Lang::Bit | Lang::StdUlogic)) {
                    out.binary(MATCHING_EQUALITY, t, t, e);
                }
                if edef.as_ref().is_some_and(TypeDef::character_literals_only) {
                    out.func("to_string", &[("value", t)], &string);
                }
                if is(Lang::BitVector) {
                    for n in [
                        "to_bstring",
                        "to_binary_string",
                        "to_ostring",
                        "to_octal_string",
                        "to_hstring",
                        "to_hex_string",
                    ] {
                        out.func(n, &[("value", t)], &string);
                    }
                }
            }
        }
        TypeKind::Record { .. } | TypeKind::Interface => {
            out.binary(EQUALITY, t, t, &boolean);
        }
        TypeKind::Access { .. } => {
            out.binary(EQUALITY, t, t, &boolean);
            out.procedure(
                "deallocate",
                vec![param("p", ObjectClass::Variable, Mode::Inout, t)],
            );
        }
        TypeKind::File { of } => {
            let kind = lang_ty(lang, Lang::FileOpenKind);
            let status = lang_ty(lang, Lang::FileOpenStatus);
            let f = || param("f", ObjectClass::File, Mode::In, t);
            let name = || param("external_name", ObjectClass::Constant, Mode::In, &string);
            let open_kind = || param("open_kind", ObjectClass::Constant, Mode::In, &kind);
            out.procedure("file_open", vec![f(), name(), open_kind()]);
            out.procedure(
                "file_open",
                vec![
                    param("status", ObjectClass::Variable, Mode::Out, &status),
                    f(),
                    name(),
                    open_kind(),
                ],
            );
            out.procedure("file_close", vec![f()]);
            out.procedure(
                "read",
                vec![
                    f(),
                    param("value", ObjectClass::Variable, Mode::Out, &of.base),
                ],
            );
            let unbounded = matches!(
                defs.def(&of.base),
                Some(TypeDef {
                    kind: TypeKind::Array {
                        constrained: false,
                        ..
                    },
                    ..
                })
            ) && of.constraint.is_none()
                && !of_is_constrained_subtype(defs, of);
            if unbounded {
                out.procedure(
                    "read",
                    vec![
                        f(),
                        param("value", ObjectClass::Variable, Mode::Out, &of.base),
                        param("length", ObjectClass::Variable, Mode::Out, &integer),
                    ],
                );
            }
            out.procedure(
                "write",
                vec![
                    f(),
                    param("value", ObjectClass::Constant, Mode::In, &of.base),
                ],
            );
            out.procedure("flush", vec![f()]);
            out.func("endfile", &[("f", t)], &boolean);
            if let Some(last) = out.ops.last_mut() {
                last.params[0].class = ObjectClass::File;
            }
        }
        TypeKind::Protected | TypeKind::Incomplete { .. } => {}
    }
    out.ops
}

/// Whether the type mark of a file type denotes an index-constrained
/// subtype of an unbounded array type.
fn of_is_constrained_subtype(defs: &mut dyn Defs, of: &Subtype) -> bool {
    let _ = defs;
    match &of.mark {
        Some(k) => !matches!(&of.base, Ty::Decl(b) if b == k),
        None => false,
    }
}

/// Operations of every scalar type (LRM 5.2.6, 9.2.3).
fn scalar(out: &mut Out, t: &Ty, boolean: &Ty, string: &Ty) {
    out.binary(EQUALITY, t, t, boolean);
    out.binary(ORDERING, t, t, boolean);
    out.binary(&["minimum", "maximum"], t, t, t);
    out.func("to_string", &[("value", t)], string);
}
