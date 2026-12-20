//! The body of a configuration declaration (LRM 3.4): declarative part,
//! verification unit bindings, and nested block and component configurations.
use super::declarations::{
    Region, binding_indication, declarative_part, labelled_list, vunit_binding,
};
use super::expressions::discrete_range;
use super::names::type_mark;
use super::statements::{end_statement, stray_end};
use super::units::use_clause;
use super::{at_hard_boundary, code, is_identifier};
use crate::Kind;
use crate::parser::core::{NESTING_LIMIT, Parser};
use crate::syntax::SyntaxKind;

/// Everything between `is` and the closing `end` of a configuration declaration.
pub(super) fn configuration_body(p: &mut Parser<'_>) {
    declarative_part(p, Region::Configuration);
    while at_vunit_binding(p) {
        vunit_binding(p);
    }
    if p.at(Kind::For) {
        block_configuration(p);
    } else {
        p.missing("expected a block configuration");
    }
    while p.at(Kind::End) && p.nth_at(1, Kind::For) {
        stray_end(p, "'end for' closes no open block configuration");
    }
}

fn at_vunit_binding(p: &Parser<'_>) -> bool {
    p.at(Kind::Use) && p.nth_at(1, Kind::Vunit)
}

/// `for block_specification {use_clause} {configuration_item} end for ;`
fn block_configuration(p: &mut Parser<'_>) {
    if !enter_configuration(p) {
        return;
    }
    let m = p.start();
    p.open.push(Kind::For);
    p.bump();
    let s = p.start();
    if type_mark(p).is_none() {
        p.missing("expected a block specification");
    }
    if p.eat(Kind::LeftParen) {
        discrete_range(p);
        p.expect(Kind::RightParen, "expected ')'");
    }
    s.complete(p, SyntaxKind::BlockSpecification);
    while p.at(Kind::Use) && !at_vunit_binding(p) {
        p.synchronized();
        use_clause(p);
    }
    configuration_items(p);
    end_statement(p, &[Kind::For], None);
    p.open.pop();
    m.complete(p, SyntaxKind::BlockConfiguration);
    p.leave();
}

fn configuration_items(p: &mut Parser<'_>) {
    loop {
        match p.current() {
            None | Some(Kind::End) => break,
            _ if at_hard_boundary(p) => break,
            Some(Kind::For) => {
                p.synchronized();
                if at_component_specification(p) {
                    component_configuration(p);
                } else {
                    block_configuration(p);
                }
            }
            _ => {
                p.error_token(code::SYNTAX, "expected 'for' or 'end'");
                let e = p.start();
                loop {
                    let semicolon = p.at(Kind::Semicolon);
                    p.bump();
                    if semicolon || p.at_end() || p.at_any(&[Kind::For, Kind::End]) {
                        break;
                    }
                    if at_hard_boundary(p) {
                        break;
                    }
                }
                e.complete(p, SyntaxKind::Error);
            }
        }
    }
}

/// `for all :`, `for others :` or `for label {, label} :`.
fn at_component_specification(p: &Parser<'_>) -> bool {
    match p.nth(1) {
        Some(Kind::All | Kind::Others) => true,
        k if is_identifier(k) => p.nth_at(2, Kind::Comma) || p.nth_at(2, Kind::Colon),
        _ => false,
    }
}

/// `for component_specification [binding_indication ;] {vunit binding}
/// [block_configuration] end for ;`
fn component_configuration(p: &mut Parser<'_>) {
    if !enter_configuration(p) {
        return;
    }
    let m = p.start();
    p.open.push(Kind::For);
    p.bump();
    let spec = p.start();
    labelled_list(p, SyntaxKind::InstantiationList);
    spec.complete(p, SyntaxKind::ComponentSpecification);
    if p.at_any(&[Kind::Generic, Kind::Port]) || (p.at(Kind::Use) && !at_vunit_binding(p)) {
        binding_indication(p);
        p.expect(Kind::Semicolon, "expected ';'");
    }
    while at_vunit_binding(p) {
        vunit_binding(p);
    }
    if p.at(Kind::For) {
        block_configuration(p);
    }
    end_statement(p, &[Kind::For], None);
    p.open.pop();
    m.complete(p, SyntaxKind::ComponentConfiguration);
    p.leave();
}

/// Enter a nested configuration item. At the nesting limit, report DT0104 and
/// skip the item through its matching `end for ;` into one error node.
fn enter_configuration(p: &mut Parser<'_>) -> bool {
    if p.depth < NESTING_LIMIT {
        p.depth += 1;
        return true;
    }
    let range = p.current_range();
    p.report(code::NESTING, "nesting limit exceeded", range);
    let e = p.start();
    let mut open = 0usize;
    while let Some(k) = p.current() {
        if at_hard_boundary(p) {
            break;
        }
        if k == Kind::End && p.nth_at(1, Kind::For) {
            open = open.saturating_sub(1);
            p.bump_quiet();
            p.bump_quiet();
            if open == 0 {
                p.eat(Kind::Semicolon);
                break;
            }
            continue;
        }
        if k == Kind::For {
            open += 1;
        }
        if k == Kind::End && open == 0 {
            break;
        }
        p.bump_quiet();
    }
    e.complete(p, SyntaxKind::Error);
    false
}
