//! Interface declarations that cannot have a default expression (LRM
//! 1076-2008 6.5.2): an interface object of mode linkage, a formal signal
//! parameter and a formal variable parameter of a mode other than in. An
//! interface object of a protected type is the fourth case, reported with
//! the rules of protected types (`prot_init`).
use super::code;
use super::engine::Engine;
use super::model::Issue;
use crate::hir::{DeclId, DeclKind, ExprId, ListKind, Mode, ObjectClass};

impl Engine<'_> {
    /// Report the default expression `init` of interface declaration `d`
    /// when the declaration cannot have one. The default is typed as usual
    /// beforehand, so its own errors are reported too.
    pub(super) fn dflt_check(&mut self, d: DeclId, init: ExprId) {
        let kind = super::stmt::arena_tree(self.db, self.arena)
            .decl(d)
            .kind
            .clone();
        let DeclKind::InterfaceObject {
            list, class, mode, ..
        } = kind
        else {
            return;
        };
        let what = match (list, class, mode) {
            (_, _, Mode::Linkage) => "an interface object of mode linkage",
            (ListKind::Parameter, ObjectClass::Signal, _) => "a signal parameter",
            (ListKind::Parameter, ObjectClass::Variable, Mode::In) => return,
            (ListKind::Parameter, ObjectClass::Variable, _) => {
                "a variable parameter of mode out or inout"
            }
            _ => return,
        };
        self.out.issues.push(Issue {
            related: Vec::new(),
            code: code::DEFAULT,
            expr: init,
            message: format!("{what} cannot have a default expression (LRM 6.5.2)"),
        });
    }
}
