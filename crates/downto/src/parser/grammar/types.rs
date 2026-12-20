//! Type definitions, subtype indications, resolution indications and
//! constraints (LRM 5, 6.2, 6.3).
use super::declarations::{Region, declarative_part};
use super::expressions::{discrete_range, range};
use super::names::type_mark;
use super::{at_foreign_end, code, defining_name, identifier_list, is_identifier};
use crate::Kind;
use crate::parser::core::Parser;
use crate::syntax::SyntaxKind;

/// `type id [is type_definition] ;`
pub(super) fn type_declaration(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let name = defining_name(p, &[Kind::Is, Kind::Semicolon]);
    if p.eat(Kind::Is) {
        type_definition(p, name);
    }
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::TypeDeclaration);
}

fn type_definition(p: &mut Parser<'_>, name: Option<&str>) {
    match p.current() {
        Some(Kind::LeftParen) => enumeration(p),
        Some(Kind::Range) => {
            let m = p.start();
            p.bump();
            range(p);
            if p.at(Kind::Units) {
                physical_units(p, name);
                m.complete(p, SyntaxKind::PhysicalTypeDefinition);
            } else {
                m.complete(p, SyntaxKind::RangeTypeDefinition);
            }
        }
        Some(Kind::Array) => array(p),
        Some(Kind::Record) => record(p, name),
        Some(Kind::Access) => {
            let m = p.start();
            p.bump();
            subtype_indication(p);
            m.complete(p, SyntaxKind::AccessTypeDefinition);
        }
        Some(Kind::File) => {
            let m = p.start();
            p.bump();
            p.expect(Kind::Of, "expected 'of'");
            if type_mark(p).is_none() {
                p.missing("expected a type mark");
            }
            m.complete(p, SyntaxKind::FileTypeDefinition);
        }
        Some(Kind::Protected) => protected(p, name),
        _ => p.missing("expected a type definition"),
    }
}

/// `( literal {, literal} )` with identifiers and character literals.
fn enumeration(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    loop {
        if p.at_any(&[
            Kind::Identifier,
            Kind::ExtendedIdentifier,
            Kind::CharacterLiteral,
        ]) {
            let d = p.start();
            p.bump();
            d.complete(p, SyntaxKind::DefiningName);
        } else {
            defining_name(p, &[Kind::Comma, Kind::RightParen]);
        }
        if !p.eat(Kind::Comma) {
            break;
        }
    }
    p.expect(Kind::RightParen, "expected ')'");
    m.complete(p, SyntaxKind::EnumerationTypeDefinition);
}

/// `units primary ; {secondary = physical_literal ;} end units [name]`
fn physical_units(p: &mut Parser<'_>, name: Option<&str>) {
    p.bump();
    let primary = p.start();
    defining_name(p, &[Kind::Semicolon]);
    p.expect(Kind::Semicolon, "expected ';'");
    primary.complete(p, SyntaxKind::PrimaryUnitDeclaration);
    while is_identifier(p.current()) {
        p.synchronized();
        let m = p.start();
        p.bump_as_defining_name();
        p.expect(Kind::Equal, "expected '='");
        let literal = p.start();
        if p.at_any(&[Kind::DecimalLiteral, Kind::BasedLiteral]) {
            p.bump();
        }
        if is_identifier(p.current()) {
            let n = p.start();
            p.bump();
            n.complete(p, SyntaxKind::SimpleName);
        } else {
            p.missing("expected a unit name");
        }
        literal.complete(p, SyntaxKind::PhysicalLiteral);
        p.expect(Kind::Semicolon, "expected ';'");
        m.complete(p, SyntaxKind::SecondaryUnitDeclaration);
    }
    end_clause_without_semicolon(p, Kind::Units, name);
}

impl Parser<'_> {
    fn bump_as_defining_name(&mut self) {
        let d = self.start();
        self.bump();
        d.complete(self, SyntaxKind::DefiningName);
    }
}

/// Constrained or unbounded array definition.
fn array(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    if !p.at(Kind::LeftParen) {
        p.expect(Kind::LeftParen, "expected '('");
    } else if at_index_subtype_definition(p, 1) {
        p.bump();
        if p.enter() {
            let mut mixed = false;
            loop {
                if at_index_subtype_definition(p, 0) {
                    let d = p.start();
                    type_mark(p);
                    p.bump();
                    p.bump();
                    d.complete(p, SyntaxKind::IndexSubtypeDefinition);
                } else {
                    if !mixed {
                        p.error(
                            code::SYNTAX,
                            "expected 'range <>' in an unbounded array definition",
                        );
                    }
                    mixed = true;
                    discrete_range(p);
                }
                if !p.eat(Kind::Comma) {
                    break;
                }
            }
            p.leave();
            p.expect(Kind::RightParen, "expected ')'");
        }
    } else {
        index_constraint(p);
    }
    p.expect(Kind::Of, "expected 'of'");
    subtype_indication(p);
    m.complete(p, SyntaxKind::ArrayTypeDefinition);
}

/// `type_mark range <>` starting `n` tokens ahead.
fn at_index_subtype_definition(p: &Parser<'_>, mut n: usize) -> bool {
    if !is_identifier(p.nth(n)) {
        return false;
    }
    while p.nth_at(n + 1, Kind::Dot) && is_identifier(p.nth(n + 2)) {
        n += 2;
    }
    p.nth_at(n + 1, Kind::Range) && p.nth_at(n + 2, Kind::Box)
}

/// `record element_declaration {element_declaration} end record [name]`
fn record(p: &mut Parser<'_>, name: Option<&str>) {
    let m = p.start();
    p.bump();
    if p.at(Kind::End) {
        p.error(code::SYNTAX, "expected an element declaration");
    }
    // Element declarations start with an identifier, or a misused reserved
    // word followed by `:` or `,`. Anything else means the record is not
    // closed.
    while (is_identifier(p.current())
        || (!p.at(Kind::End) && p.nth_at(1, Kind::Colon))
        || (!p.at(Kind::End) && p.nth_at(1, Kind::Comma)))
        && !super::at_hard_boundary(p)
    {
        p.synchronized();
        let e = p.start();
        let before = p.current_range().start;
        identifier_list(p);
        p.expect(Kind::Colon, "expected ':'");
        subtype_indication(p);
        if !p.expect(Kind::Semicolon, "expected ';'") {
            p.skip_balanced(&[Kind::End]);
        }
        e.complete(p, SyntaxKind::ElementDeclaration);
        if p.current_range().start == before {
            break;
        }
    }
    end_clause_without_semicolon(p, Kind::Record, name);
    m.complete(p, SyntaxKind::RecordTypeDefinition);
}

/// Protected type declaration or body.
fn protected(p: &mut Parser<'_>, name: Option<&str>) {
    let m = p.start();
    p.bump();
    let body = p.eat(Kind::Body);
    if !p.enter() {
        m.complete(p, SyntaxKind::Error);
        return;
    }
    let region = if body {
        Region::ProtectedBody
    } else {
        Region::ProtectedDeclaration
    };
    declarative_part(p, region);
    p.leave();
    if !p.at(Kind::End) || at_foreign_end(p, &[Kind::Protected]) {
        // Leave whatever follows to the enclosing construct.
        p.error(code::SYNTAX, "expected 'end protected'");
        p.missing_token(Kind::End);
        p.missing_token(Kind::Protected);
        if body {
            p.missing_token(Kind::Body);
        }
    } else {
        p.bump();
        p.expect(Kind::Protected, "expected 'end protected'");
        if body {
            p.expect(Kind::Body, "expected 'end protected body'");
        }
        closing_name(p, name);
    }
    let kind = if body {
        SyntaxKind::ProtectedTypeBody
    } else {
        SyntaxKind::ProtectedTypeDefinition
    };
    m.complete(p, kind);
}

/// `end keyword [name]` where the enclosing declaration supplies the semicolon.
fn end_clause_without_semicolon(p: &mut Parser<'_>, keyword: Kind, name: Option<&str>) {
    if !p.at(Kind::End) || at_foreign_end(p, &[keyword]) {
        // Leave whatever follows to the enclosing construct.
        let message = if keyword == Kind::Record {
            "expected 'end record'"
        } else {
            "expected 'end units'"
        };
        p.error(code::SYNTAX, message);
        p.missing_token(Kind::End);
        p.missing_token(keyword);
        return;
    }
    p.bump();
    p.expect(keyword, "expected the closing reserved word");
    closing_name(p, name);
}

fn closing_name(p: &mut Parser<'_>, name: Option<&str>) {
    if is_identifier(p.current()) {
        let range = p.current_range();
        let text = p.nth_text(0);
        let c = p.start();
        p.bump();
        c.complete(p, SyntaxKind::ClosingName);
        if let Some(name) = name
            && !super::same_designator(name, text)
        {
            p.report_always(
                code::CLOSING_NAME,
                "closing name differs from opening name",
                range,
            );
        }
    }
}

/// `[resolution_indication] type_mark [constraint]`
pub(super) fn subtype_indication(p: &mut Parser<'_>) {
    let m = p.start();
    if p.at(Kind::LeftParen) {
        resolution_indication(p);
        if type_mark(p).is_none() {
            p.missing("expected a type mark");
        }
    } else {
        let Some(first) = type_mark(p) else {
            m.abandon(p);
            p.missing("expected a subtype indication");
            return;
        };
        // `resolved std_ulogic`: the first name is a resolution function.
        if is_identifier(p.current()) {
            let r = first.precede(p);
            r.complete(p, SyntaxKind::ResolutionIndication);
            type_mark(p);
        }
    }
    constraint(p);
    m.complete(p, SyntaxKind::SubtypeIndication);
}

/// Optional constraint after a type mark.
pub(super) fn constraint(p: &mut Parser<'_>) {
    if p.at(Kind::Range) {
        let m = p.start();
        p.bump();
        range(p);
        m.complete(p, SyntaxKind::RangeConstraint);
    } else if p.at(Kind::LeftParen) {
        array_or_record_constraint(p);
    }
}

/// `( element_resolution )` with an array element or record resolution inside.
fn resolution_indication(p: &mut Parser<'_>) {
    let m = p.start();
    if !p.at(Kind::LeftParen) {
        if type_mark(p).is_none() {
            p.missing("expected a resolution function name");
        }
        m.complete(p, SyntaxKind::ResolutionIndication);
        return;
    }
    p.bump();
    if !p.enter() {
        m.complete(p, SyntaxKind::ResolutionIndication);
        return;
    }
    if is_identifier(p.current()) && (is_identifier(p.nth(1)) || p.nth_at(1, Kind::LeftParen)) {
        let r = p.start();
        loop {
            let e = p.start();
            let n = p.start();
            p.bump();
            n.complete(p, SyntaxKind::SimpleName);
            resolution_indication(p);
            e.complete(p, SyntaxKind::RecordElementResolution);
            if !p.eat(Kind::Comma) {
                break;
            }
            if !is_identifier(p.current()) {
                p.missing("expected a record element name");
                break;
            }
        }
        r.complete(p, SyntaxKind::RecordResolution);
    } else {
        let a = p.start();
        resolution_indication(p);
        a.complete(p, SyntaxKind::ArrayElementResolution);
    }
    p.leave();
    p.expect(Kind::RightParen, "expected ')'");
    m.complete(p, SyntaxKind::ResolutionIndication);
}

/// Index or record constraint, possibly followed by element constraints.
fn array_or_record_constraint(p: &mut Parser<'_>) {
    if at_record_constraint(p) {
        record_constraint(p);
        return;
    }
    let Some(index) = index_constraint(p) else {
        return;
    };
    if p.at(Kind::LeftParen) {
        let m = index.precede(p);
        if p.enter() {
            array_or_record_constraint(p);
            p.leave();
        }
        m.complete(p, SyntaxKind::ArrayConstraint);
    }
}

/// `(name (` where the parenthesized part is not followed by a range keyword.
fn at_record_constraint(p: &Parser<'_>) -> bool {
    if !(is_identifier(p.nth(1)) && p.nth_at(2, Kind::LeftParen)) {
        return false;
    }
    let mut depth = 0usize;
    let mut n = 2;
    while let Some(k) = p.nth(n) {
        match k {
            Kind::LeftParen => depth += 1,
            Kind::RightParen => {
                depth -= 1;
                // An element constraint may chain several groups, as in
                // `a(open)(7 downto 0)`.
                if depth == 0 && !p.nth_at(n + 1, Kind::LeftParen) {
                    return p.nth_at(n + 1, Kind::Comma) || p.nth_at(n + 1, Kind::RightParen);
                }
            }
            Kind::Semicolon => return false,
            _ => {}
        }
        n += 1;
    }
    false
}

/// `( record_element_constraint {, record_element_constraint} )`
fn record_constraint(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    if !p.enter() {
        m.complete(p, SyntaxKind::RecordConstraint);
        return;
    }
    loop {
        let e = p.start();
        if is_identifier(p.current()) {
            let n = p.start();
            p.bump();
            n.complete(p, SyntaxKind::SimpleName);
        } else {
            p.missing("expected a record element name");
        }
        if p.at(Kind::LeftParen) {
            array_or_record_constraint(p);
        } else {
            p.missing("expected an element constraint");
        }
        e.complete(p, SyntaxKind::RecordElementConstraint);
        if !p.eat(Kind::Comma) {
            break;
        }
    }
    p.leave();
    p.expect(Kind::RightParen, "expected ')'");
    m.complete(p, SyntaxKind::RecordConstraint);
}

/// `( discrete_range {, discrete_range} )` or `(open)`.
pub(super) fn index_constraint(p: &mut Parser<'_>) -> Option<crate::parser::core::CompletedMarker> {
    let m = p.start();
    p.bump();
    if !p.enter() {
        return Some(m.complete(p, SyntaxKind::IndexConstraint));
    }
    if !p.eat(Kind::Open) {
        loop {
            discrete_range(p);
            if !p.eat(Kind::Comma) {
                break;
            }
        }
    }
    p.leave();
    p.expect(Kind::RightParen, "expected ')'");
    Some(m.complete(p, SyntaxKind::IndexConstraint))
}
