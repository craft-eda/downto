//! Design files, context clauses and library units (LRM 3, 4.7 to 4.9, 13).
use super::declarations::{Region, declarative_part};
use super::interfaces::{generic_clause, generic_map_aspect, port_clause};
use super::names::type_mark;
use super::opaque::{opaque_configuration, opaque_statements};
use super::{at_hard_boundary, at_unit_start, code, defining_name, end_clause, is_identifier};
use crate::Kind;
use crate::parser::core::Parser;
use crate::syntax::SyntaxKind;

pub(crate) fn source_file(p: &mut Parser<'_>) {
    let m = p.start();
    while !p.at_end() {
        if at_unit_start(p) {
            design_unit(p);
            continue;
        }
        // Not a unit: report once and skip to the next unit header.
        p.synchronized();
        p.error_token(code::EXPECTED_UNIT, "expected design unit");
        let e = p.start();
        p.bump_quiet();
        while !p.at_end() && !at_unit_start(p) {
            p.bump_quiet();
        }
        e.complete(p, SyntaxKind::Error);
    }
    m.complete(p, SyntaxKind::SourceFile);
}

fn design_unit(p: &mut Parser<'_>) {
    p.synchronized();
    let m = p.start();
    loop {
        match p.current() {
            Some(Kind::Library) => library_clause(p),
            Some(Kind::Use) => use_clause(p),
            Some(Kind::Context) if !at_context_declaration(p) => context_reference(p),
            _ => break,
        }
        p.synchronized();
    }
    match p.current() {
        Some(Kind::Entity) => entity_declaration(p),
        Some(Kind::Architecture) => architecture_body(p),
        Some(Kind::Package) => {
            package(p, false);
        }
        Some(Kind::Configuration) => configuration_declaration(p),
        Some(Kind::Context) => context_declaration(p),
        Some(Kind::Vunit | Kind::Vmode | Kind::Vprop) => verification_unit(p),
        _ => {
            // Context items without a library unit.
            p.error_token(code::EXPECTED_UNIT, "expected design unit");
            if !p.at_end() && !at_unit_start(p) {
                let e = p.start();
                while !p.at_end() && !at_unit_start(p) {
                    p.bump_quiet();
                }
                e.complete(p, SyntaxKind::Error);
            }
        }
    }
    m.complete(p, SyntaxKind::DesignUnit);
}

fn at_context_declaration(p: &Parser<'_>) -> bool {
    is_identifier(p.nth(1)) && p.nth_at(2, Kind::Is)
}

fn library_clause(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    simple_name_list(p);
    p.expect(Kind::Semicolon, "expected ';' after library clause");
    m.complete(p, SyntaxKind::LibraryClause);
}

fn simple_name_list(p: &mut Parser<'_>) {
    loop {
        if is_identifier(p.current()) {
            let n = p.start();
            p.bump();
            n.complete(p, SyntaxKind::SimpleName);
        } else {
            p.missing("expected an identifier");
        }
        if !p.eat(Kind::Comma) {
            break;
        }
    }
}

/// `use selected_name {, selected_name} ;`
pub(super) fn use_clause(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    selected_name_list(p);
    p.expect(Kind::Semicolon, "expected ';' after use clause");
    m.complete(p, SyntaxKind::UseClause);
}

fn selected_name_list(p: &mut Parser<'_>) {
    loop {
        let start = p.current_range().start;
        match type_mark(p) {
            Some(n) if n.kind() == SyntaxKind::SelectedName => {}
            Some(_) => p.report(
                code::SYNTAX,
                "expected a selected name",
                start..p.previous_end(),
            ),
            None => {}
        }
        if !p.eat(Kind::Comma) {
            break;
        }
    }
}

fn context_reference(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    selected_name_list(p);
    p.expect(Kind::Semicolon, "expected ';' after context reference");
    m.complete(p, SyntaxKind::ContextReference);
}

const UNIT_END: &str = "expected 'end' in design unit";

fn entity_declaration(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let name = defining_name(p, &[Kind::Is]);
    p.expect(Kind::Is, "expected 'is'");
    if p.at(Kind::Generic) {
        generic_clause(p);
    }
    if p.at(Kind::Port) {
        port_clause(p);
    }
    declarative_part(p, Region::Entity);
    let mut closed = true;
    if p.eat(Kind::Begin) {
        closed = opaque_statements(p);
    }
    if !closed {
        p.missing_token(Kind::End);
    } else {
        end_clause(p, &[Kind::Entity], false, name, UNIT_END);
    }
    m.complete(p, SyntaxKind::EntityDeclaration);
}

fn architecture_body(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let name = defining_name(p, &[Kind::Of]);
    p.expect(Kind::Of, "expected 'of'");
    if is_identifier(p.current()) {
        type_mark(p);
    } else {
        p.missing("expected an identifier");
    }
    p.expect(Kind::Is, "expected 'is'");
    declarative_part(p, Region::Block);
    let closed = if p.expect(Kind::Begin, "expected 'begin'") || !p.at(Kind::End) {
        opaque_statements(p)
    } else {
        true
    };
    if closed {
        end_clause(p, &[Kind::Architecture], false, name, UNIT_END);
    } else {
        p.missing_token(Kind::End);
    }
    m.complete(p, SyntaxKind::ArchitectureBody);
}

/// Package declaration, package body or package instantiation, as a library
/// unit or a nested declaration.
pub(super) fn package(p: &mut Parser<'_>, local: bool) -> SyntaxKind {
    let m = p.start();
    p.bump();
    if p.eat(Kind::Body) {
        let name = defining_name(p, &[Kind::Is]);
        p.expect(Kind::Is, "expected 'is'");
        declarative_part(
            p,
            if local {
                Region::LocalPackageBody
            } else {
                Region::PackageBody
            },
        );
        end_clause(p, &[Kind::Package, Kind::Body], false, name, UNIT_END);
        return m.complete(p, SyntaxKind::PackageBody).kind();
    }
    let name = defining_name(p, &[Kind::Is]);
    p.expect(Kind::Is, "expected 'is'");
    if p.eat(Kind::New) {
        name_or_missing(p);
        if p.at(Kind::Generic) {
            generic_map_aspect(p, false);
        }
        p.expect(Kind::Semicolon, "expected ';'");
        return m.complete(p, SyntaxKind::PackageInstantiation).kind();
    }
    if p.at(Kind::Generic) {
        generic_clause(p);
        if p.at(Kind::Generic) {
            generic_map_aspect(p, false);
            p.expect(Kind::Semicolon, "expected ';'");
        }
    }
    declarative_part(
        p,
        if local {
            Region::LocalPackage
        } else {
            Region::Package
        },
    );
    end_clause(p, &[Kind::Package], false, name, UNIT_END);
    m.complete(p, SyntaxKind::PackageDeclaration).kind()
}

fn name_or_missing(p: &mut Parser<'_>) {
    if is_identifier(p.current()) {
        type_mark(p);
    } else {
        p.missing("expected a name");
    }
}

fn configuration_declaration(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let name = defining_name(p, &[Kind::Of]);
    p.expect(Kind::Of, "expected 'of'");
    name_or_missing(p);
    p.expect(Kind::Is, "expected 'is'");
    if opaque_configuration(p) {
        end_clause(p, &[Kind::Configuration], false, name, UNIT_END);
    } else {
        p.missing_token(Kind::End);
    }
    m.complete(p, SyntaxKind::ConfigurationDeclaration);
}

fn context_declaration(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let name = defining_name(p, &[Kind::Is]);
    p.expect(Kind::Is, "expected 'is'");
    loop {
        p.synchronized();
        match p.current() {
            Some(Kind::Library) => library_clause(p),
            Some(Kind::Use) => use_clause(p),
            Some(Kind::Context) => context_reference(p),
            _ => break,
        }
    }
    end_clause(p, &[Kind::Context], false, name, UNIT_END);
    m.complete(p, SyntaxKind::ContextDeclaration);
}

/// PSL verification units are kept as balanced tokens through the closing brace.
fn verification_unit(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let mut braces = 0usize;
    let mut opened = false;
    while let Some(k) = p.current() {
        if braces == 0 && (at_hard_boundary(p) || (opened && at_unit_start(p))) {
            break;
        }
        match k {
            Kind::LeftBrace => {
                braces += 1;
                opened = true;
            }
            Kind::RightBrace => braces = braces.saturating_sub(1),
            _ => {}
        }
        p.bump();
        if opened && braces == 0 {
            break;
        }
    }
    if !opened || braces > 0 {
        p.expect(
            Kind::RightBrace,
            "expected '}' to close the verification unit",
        );
    }
    m.complete(p, SyntaxKind::VerificationUnit);
}
