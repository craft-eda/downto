//! Generic, port and parameter interface lists and map aspects (LRM 6.5).
use super::declarations::subprogram_specification;
use super::expressions::{association_list, expression};
use super::names::{name, type_mark};
use super::types::subtype_indication;
use super::{at_hard_boundary, code, defining_name, identifier_list, is_identifier};
use crate::Kind;
use crate::parser::core::Parser;
use crate::syntax::SyntaxKind;

/// `generic ( interface_list ) ;`
pub(super) fn generic_clause(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    interface_list(p, true);
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::GenericClause);
}

/// The generic clause of a subprogram header, which has no semicolon.
pub(super) fn generic_clause_without_semicolon(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    interface_list(p, true);
    m.complete(p, SyntaxKind::GenericClause);
}

/// `port ( interface_list ) ;`
pub(super) fn port_clause(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    interface_list(p, false);
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::PortClause);
}

/// `[parameter] ( interface_list )`
pub(super) fn parameter_list(p: &mut Parser<'_>) {
    let m = p.start();
    p.eat(Kind::Parameter);
    interface_list(p, false);
    m.complete(p, SyntaxKind::ParameterList);
}

/// `generic map ( association_list )`. Interface packages also accept `(<>)`
/// and `(default)`.
pub(super) fn generic_map_aspect(p: &mut Parser<'_>, interface: bool) {
    let m = p.start();
    p.bump();
    p.expect(Kind::Map, "expected 'map'");
    if p.at(Kind::LeftParen) {
        association_list(p, interface);
    } else {
        p.expect(Kind::LeftParen, "expected '('");
    }
    m.complete(p, SyntaxKind::GenericMapAspect);
}

/// `port map ( association_list )`
pub(super) fn port_map_aspect(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    p.expect(Kind::Map, "expected 'map'");
    if p.at(Kind::LeftParen) {
        association_list(p, false);
    } else {
        p.expect(Kind::LeftParen, "expected '('");
    }
    m.complete(p, SyntaxKind::PortMapAspect);
}

/// Tokens that cannot occur inside an interface list, so a missing `)` is
/// reported there instead of swallowing what follows the list. Only generic
/// lists hold type, subprogram and package interfaces, so elsewhere those
/// reserved words start the next declaration.
fn at_list_exit(p: &Parser<'_>, generic: bool) -> bool {
    (!generic
        && p.at_any(&[
            Kind::Function,
            Kind::Procedure,
            Kind::Pure,
            Kind::Impure,
            Kind::Type,
            Kind::Package,
        ]))
        || p.at_end()
        || p.at_any(&[
            Kind::End,
            Kind::Begin,
            Kind::Is,
            Kind::Return,
            Kind::Port,
            Kind::Generic,
        ])
        || at_hard_boundary(p)
}

/// `( interface_element { ; interface_element } )`
fn interface_list(p: &mut Parser<'_>, generic: bool) {
    let m = p.start();
    if !p.expect(Kind::LeftParen, "expected '('") {
        m.complete(p, SyntaxKind::InterfaceList);
        return;
    }
    if !p.enter() {
        m.complete(p, SyntaxKind::InterfaceList);
        return;
    }
    loop {
        if p.at(Kind::RightParen) || at_list_exit(p, generic) {
            // After `;`, a reserved word that starts the next declaration
            // means the list itself was left open.
            if at_list_exit(p, generic) && !at_list_exit(p, true) {
                p.error(code::SYNTAX, "expected ')'");
            } else {
                p.error(code::SYNTAX, "expected an interface declaration");
            }
            break;
        }
        interface_element(p);
        if !p.at_any(&[Kind::Semicolon, Kind::RightParen]) && !at_list_exit(p, generic) {
            p.error(code::SYNTAX, "expected ';' or ')'");
            let e = p.start();
            p.skip_balanced(&[Kind::Semicolon, Kind::RightParen]);
            e.complete(p, SyntaxKind::Error);
        }
        if !p.eat(Kind::Semicolon) {
            break;
        }
    }
    p.leave();
    p.expect(Kind::RightParen, "expected ')'");
    m.complete(p, SyntaxKind::InterfaceList);
}

fn interface_element(p: &mut Parser<'_>) {
    let m = p.start();
    match p.current() {
        Some(Kind::Type) => {
            p.bump();
            defining_name(p, &[Kind::Semicolon, Kind::RightParen]);
            m.complete(p, SyntaxKind::InterfaceTypeDeclaration);
        }
        Some(Kind::Function | Kind::Procedure | Kind::Pure | Kind::Impure) => {
            subprogram_specification(p);
            if p.eat(Kind::Is) && !p.eat(Kind::Box) {
                if is_identifier(p.current()) || p.at(Kind::StringLiteral) {
                    name(p);
                } else {
                    p.missing("expected a subprogram name or '<>'");
                }
            }
            m.complete(p, SyntaxKind::InterfaceSubprogramDeclaration);
        }
        Some(Kind::Package) => {
            p.bump();
            defining_name(p, &[Kind::Is]);
            p.expect(Kind::Is, "expected 'is'");
            p.expect(Kind::New, "expected 'new'");
            if type_mark(p).is_none() {
                p.missing("expected a package name");
            }
            if p.at(Kind::Generic) {
                generic_map_aspect(p, true);
            } else {
                p.expect(Kind::Generic, "expected 'generic map'");
            }
            m.complete(p, SyntaxKind::InterfacePackageDeclaration);
        }
        _ => {
            if p.at_any(&[Kind::Constant, Kind::Signal, Kind::Variable, Kind::File]) {
                p.bump();
            }
            identifier_list(p);
            p.expect(Kind::Colon, "expected ':'");
            if p.at_any(&[
                Kind::In,
                Kind::Out,
                Kind::Inout,
                Kind::Buffer,
                Kind::Linkage,
            ]) {
                p.bump();
            }
            subtype_indication(p);
            p.eat(Kind::Bus);
            if p.eat(Kind::Assign) {
                expression(p);
            }
            m.complete(p, SyntaxKind::InterfaceObjectDeclaration);
        }
    }
}
