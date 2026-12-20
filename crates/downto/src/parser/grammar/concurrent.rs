//! Concurrent statements (LRM 11): processes, blocks, component
//! instantiations, generates, concurrent assignments, procedure calls and
//! assertions, and PSL directives kept as tokens.
//!
//! `label : name ;` is a component instantiation without maps or a
//! procedure call without parameters. Syntax cannot tell them apart, so it
//! becomes an AmbiguousInstantiationOrCall node. Every other form is decided
//! by its first tokens or by the token after the name.
use super::declarations::{Region, declarative_part, starts_declaration};
use super::expressions::expression;
use super::interfaces::{generic_clause, generic_map_aspect, port_clause, port_map_aspect};
use super::names::type_mark;
use super::statements::{
    assertion, at_stray_end, choices, closes_unit, closing_label, delay_mechanism,
    end_of_statement, end_statement, enter_statement, header_keyword, label, misplaced_statement,
    parameter_specification, process_body, selected_assignment, sensitivity_list, skip_statement,
    stray_end, target, waveform_or_conditional,
};
use super::{at_hard_boundary, code, is_identifier};
use crate::Kind;
use crate::parser::core::Parser;
use crate::syntax::SyntaxKind;

/// Statement parts with distinct sets of permitted statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    /// Passive statements only: processes, assertions, procedure calls and PSL.
    Entity,
    /// Architectures, blocks and generate bodies.
    Architecture,
}

/// Concurrent statements up to `end`, one of `stops` or a unit boundary.
pub(super) fn concurrent_statements(p: &mut Parser<'_>, part: Part, stops: &[Kind]) {
    let m = p.start();
    loop {
        if p.at_end() || p.at_any(stops) || at_hard_boundary(p) {
            break;
        }
        if p.at(Kind::End) {
            if !at_stray_end(p) {
                break;
            }
            stray_end(p, "'end' closes no open statement");
            continue;
        }
        if !enter_statement(p) {
            continue;
        }
        concurrent_statement(p, part);
        p.leave();
    }
    m.complete(p, SyntaxKind::ConcurrentStatements);
}

fn starts_concurrent(p: &Parser<'_>) -> bool {
    use Kind::*;
    p.at_any(&[
        Process,
        Postponed,
        Block,
        Assert,
        Assume,
        AssumeGuarantee,
        Cover,
        Restrict,
        RestrictGuarantee,
        Fairness,
        With,
        For,
        If,
        Case,
        Component,
        Entity,
        Configuration,
        Identifier,
        ExtendedIdentifier,
        LeftParen,
        DoubleLess,
    ])
}

/// Statements that `postponed` may precede.
fn postponable(kind: SyntaxKind) -> bool {
    use SyntaxKind::*;
    matches!(
        kind,
        ProcessStatement
            | ConcurrentAssertion
            | ConcurrentProcedureCall
            | ConcurrentSimpleSignalAssignment
            | ConcurrentConditionalSignalAssignment
            | ConcurrentSelectedSignalAssignment
            | Error
    )
}

fn concurrent_statement(p: &mut Parser<'_>, part: Part) {
    if starts_concurrent(p) {
        p.synchronized();
    }
    let m = p.start();
    let label = label(p);
    let postponed = p.at(Kind::Postponed).then(|| p.current_range());
    if postponed.is_some() {
        p.bump();
    }
    let start = p.current_range();
    let sequential = match p.current() {
        Some(Kind::While | Kind::Loop) => true,
        Some(Kind::If | Kind::For | Kind::Case) => {
            matches!(header_keyword(p), Some(Kind::Then | Kind::Is | Kind::Loop))
        }
        _ => false,
    };
    if sequential {
        let kind = misplaced_statement(
            p,
            "a sequential statement is not allowed in a concurrent statement part",
        );
        m.complete(p, kind);
        return;
    }
    if label.is_none()
        && p.at_any(&[
            Kind::Block,
            Kind::For,
            Kind::If,
            Kind::Case,
            Kind::Component,
            Kind::Entity,
            Kind::Configuration,
        ])
    {
        p.error_token(code::SYNTAX, "this statement requires a label");
    }
    let kind = match p.current() {
        Some(Kind::Process) => process_statement(p, label, postponed.is_some()),
        Some(Kind::Block) => block_statement(p, label),
        Some(Kind::Assert) if !at_psl_assertion(p) => {
            assertion(p);
            end_of_statement(p, "expected ';'");
            SyntaxKind::ConcurrentAssertion
        }
        Some(
            Kind::Assert
            | Kind::Assume
            | Kind::AssumeGuarantee
            | Kind::Cover
            | Kind::Restrict
            | Kind::RestrictGuarantee
            | Kind::Fairness,
        ) => {
            p.error_token(code::UNSUPPORTED, "PSL directives are not supported yet");
            skip_psl(p);
            SyntaxKind::PslDirective
        }
        Some(Kind::With) => selected_assignment(p, true),
        Some(Kind::For) => for_generate(p, label),
        Some(Kind::If) => if_generate(p, label),
        Some(Kind::Case) => case_generate(p, label),
        Some(Kind::Component | Kind::Entity | Kind::Configuration) => instantiation(p),
        Some(Kind::Identifier | Kind::ExtendedIdentifier | Kind::LeftParen | Kind::DoubleLess) => {
            name_statement(p, label.is_some(), postponed.is_some(), part)
        }
        _ => {
            p.error_token(code::SYNTAX, "expected a concurrent statement");
            skip_statement(p);
            SyntaxKind::Error
        }
    };
    if let Some(range) = postponed
        && !postponable(kind)
    {
        p.report_always(code::SYNTAX, "this statement cannot be postponed", range);
    }
    if part == Part::Entity
        && !matches!(
            kind,
            SyntaxKind::ProcessStatement
                | SyntaxKind::ConcurrentAssertion
                | SyntaxKind::ConcurrentProcedureCall
                | SyntaxKind::PslDirective
                | SyntaxKind::Error
        )
    {
        p.report_always(
            code::STATEMENT_PART,
            "statement is not allowed in an entity statement part",
            start,
        );
    }
    m.complete(p, kind);
}

/// `[postponed] process [(sensitivity_list | all)] [is] declarations begin
/// statements end [postponed] process [label] ;`
fn process_statement(p: &mut Parser<'_>, label: Option<&str>, postponed: bool) -> SyntaxKind {
    p.open.push(Kind::Process);
    p.bump();
    if p.eat(Kind::LeftParen) {
        if p.at(Kind::All) {
            let s = p.start();
            p.bump();
            s.complete(p, SyntaxKind::SensitivityList);
        } else {
            sensitivity_list(p);
        }
        p.expect(Kind::RightParen, "expected ')'");
    }
    p.eat(Kind::Is);
    process_body(p);
    let keywords: &[Kind] = if postponed {
        &[Kind::Postponed, Kind::Process]
    } else {
        &[Kind::Process]
    };
    end_statement(p, keywords, label);
    p.open.pop();
    SyntaxKind::ProcessStatement
}

/// `block [(guard)] [is] [header] declarations begin statements end block [label] ;`
fn block_statement(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::Block);
    p.bump();
    if p.eat(Kind::LeftParen) {
        expression(p);
        p.expect(Kind::RightParen, "expected ')'");
    }
    p.eat(Kind::Is);
    if p.at_any(&[Kind::Generic, Kind::Port]) {
        let h = p.start();
        let generics = p.at(Kind::Generic) && !p.nth_at(1, Kind::Map);
        if generics {
            generic_clause(p);
        }
        if p.at(Kind::Generic) {
            if !generics {
                p.error_token(
                    code::SYNTAX,
                    "a generic map requires a generic clause before it",
                );
            }
            generic_map_aspect(p, false);
            p.expect(Kind::Semicolon, "expected ';'");
        }
        let ports = p.at(Kind::Port) && !p.nth_at(1, Kind::Map);
        if ports {
            port_clause(p);
        }
        if p.at(Kind::Port) {
            if !ports {
                p.error_token(code::SYNTAX, "a port map requires a port clause before it");
            }
            port_map_aspect(p);
            p.expect(Kind::Semicolon, "expected ';'");
        }
        h.complete(p, SyntaxKind::BlockHeader);
    }
    declarative_part(p, Region::Block);
    p.expect(Kind::Begin, "expected 'begin'");
    concurrent_statements(p, Part::Architecture, &[]);
    end_statement(p, &[Kind::Block], label);
    p.open.pop();
    SyntaxKind::BlockStatement
}

/// `component name`, `entity name [(architecture)]` or `configuration name`,
/// then the map aspects.
fn instantiation(p: &mut Parser<'_>) -> SyntaxKind {
    let u = p.start();
    let entity = p.at(Kind::Entity);
    p.bump();
    if type_mark(p).is_none() {
        p.missing("expected a name");
    }
    if entity && p.eat(Kind::LeftParen) {
        if is_identifier(p.current()) {
            let n = p.start();
            p.bump();
            n.complete(p, SyntaxKind::SimpleName);
        } else {
            p.missing("expected an architecture name");
        }
        p.expect(Kind::RightParen, "expected ')'");
    }
    u.complete(p, SyntaxKind::InstantiatedUnit);
    map_aspects(p);
    end_of_statement(p, "expected ';'");
    SyntaxKind::ComponentInstantiation
}

fn map_aspects(p: &mut Parser<'_>) {
    if p.at(Kind::Generic) {
        generic_map_aspect(p, false);
    }
    if p.at(Kind::Port) {
        port_map_aspect(p);
    }
}

/// A statement that begins with a name or aggregate: a concurrent signal
/// assignment, a component instantiation without a keyword, a procedure call,
/// or the ambiguous `label : name ;`.
fn name_statement(p: &mut Parser<'_>, labelled: bool, postponed: bool, part: Part) -> SyntaxKind {
    let start = p.current_range();
    let aggregate = p.at(Kind::LeftParen);
    let target = target(p);
    match p.current() {
        Some(Kind::Assign) => {
            p.error_token(
                code::SYNTAX,
                "a variable assignment is not a concurrent statement",
            );
            end_of_statement(p, "expected ';'");
            SyntaxKind::Error
        }
        Some(Kind::LessEqual) => {
            p.bump();
            p.eat(Kind::Guarded);
            delay_mechanism(p);
            let conditional = waveform_or_conditional(p);
            end_of_statement(p, "expected ';'");
            if conditional {
                SyntaxKind::ConcurrentConditionalSignalAssignment
            } else {
                SyntaxKind::ConcurrentSimpleSignalAssignment
            }
        }
        Some(Kind::Generic | Kind::Port) if !aggregate => {
            if let Some(t) = target {
                let u = t.precede(p);
                u.complete(p, SyntaxKind::InstantiatedUnit);
            }
            if !labelled {
                p.report(
                    code::SYNTAX,
                    "this statement requires a label",
                    start.start..p.previous_end(),
                );
            }
            map_aspects(p);
            end_of_statement(p, "expected ';'");
            SyntaxKind::ComponentInstantiation
        }
        Some(Kind::Semicolon)
            if labelled
                && !postponed
                && part == Part::Architecture
                && target.is_some_and(|t| {
                    matches!(t.kind(), SyntaxKind::SimpleName | SyntaxKind::SelectedName)
                }) =>
        {
            p.bump();
            SyntaxKind::AmbiguousInstantiationOrCall
        }
        _ if aggregate => {
            end_of_statement(p, "expected '<='");
            SyntaxKind::Error
        }
        _ => {
            end_of_statement(p, "expected '<=', 'generic map', 'port map' or ';'");
            SyntaxKind::ConcurrentProcedureCall
        }
    }
}

/// `for parameter_specification generate body end generate [label] ;`
fn for_generate(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::Generate);
    p.bump();
    parameter_specification(p);
    p.expect(Kind::Generate, "expected 'generate'");
    generate_body(p, None, &[]);
    end_statement(p, &[Kind::Generate], label);
    p.open.pop();
    SyntaxKind::ForGenerate
}

/// `if [alt:] condition generate body {elsif [alt:] condition generate body}
/// [else [alt:] generate body] end generate [label] ;`
fn if_generate(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::Generate);
    loop {
        p.synchronized();
        let b = p.start();
        let otherwise = p.at(Kind::Else);
        p.bump();
        let alternative = super::statements::label(p);
        if !otherwise {
            expression(p);
        }
        p.expect(Kind::Generate, "expected 'generate'");
        let stops: &[Kind] = if otherwise {
            &[]
        } else {
            &[Kind::Elsif, Kind::Else]
        };
        generate_body(p, Some(alternative), stops);
        b.complete(p, SyntaxKind::IfGenerateBranch);
        if otherwise || !p.at_any(&[Kind::Elsif, Kind::Else]) {
            break;
        }
    }
    end_statement(p, &[Kind::Generate], label);
    p.open.pop();
    SyntaxKind::IfGenerate
}

/// `case expression generate {when [alt:] choices => body} end generate [label] ;`
fn case_generate(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::Generate);
    p.bump();
    expression(p);
    p.expect(Kind::Generate, "expected 'generate'");
    if !p.at(Kind::When) {
        p.error(code::SYNTAX, "expected 'when'");
    }
    while p.at(Kind::When) {
        p.synchronized();
        let a = p.start();
        p.bump();
        let alternative = super::statements::label(p);
        choices(p);
        p.expect(Kind::Arrow, "expected '=>'");
        generate_body(p, Some(alternative), &[Kind::When]);
        a.complete(p, SyntaxKind::CaseGenerateAlternative);
    }
    end_statement(p, &[Kind::Generate], label);
    p.open.pop();
    SyntaxKind::CaseGenerate
}

/// `[declarations begin] statements [end [alternative_label] ;]`. The
/// alternative label is None for a for generate, which has none.
fn generate_body(p: &mut Parser<'_>, alternative: Option<Option<&str>>, stops: &[Kind]) {
    let m = p.start();
    if p.at(Kind::Begin) || starts_declaration(p) {
        declarative_part(p, Region::Block);
        p.expect(Kind::Begin, "expected 'begin'");
    }
    concurrent_statements(p, Part::Architecture, stops);
    // `end [name] ;` before another unit or the end of input closes the
    // enclosing unit, not this body.
    if body_end_len(p, 0).is_some() && !closes_unit(p) {
        p.bump();
        closing_label(p, alternative.flatten());
        p.expect(Kind::Semicolon, "expected ';'");
        // A run of further `end [name] ;` directly before `end generate`
        // closes nothing: one diagnostic and one error node for the run. So
        // does a run before the next alternative, when no other open
        // generate, if or case could own that alternative; otherwise the
        // first `end` may close an inner construct that lacks its keyword.
        let mut run = 0;
        while let Some(len) = body_end_len(p, run) {
            run += len;
        }
        let closes_generate = p.nth_at(run, Kind::End) && p.nth_at(run + 1, Kind::Generate);
        let next_alternative = p.nth(run).is_some_and(|k| stops.contains(&k))
            && p.open
                .iter()
                .filter(|k| matches!(k, Kind::Generate | Kind::If | Kind::Case))
                .count()
                == 1;
        if run > 0 && (closes_generate || next_alternative) {
            p.error_token(code::SYNTAX, "'end' closes no open statement");
            let e = p.start();
            for _ in 1..run {
                p.bump_quiet();
            }
            p.bump();
            e.complete(p, SyntaxKind::Error);
        }
    }
    m.complete(p, SyntaxKind::GenerateStatementBody);
}

/// The number of tokens in an `end [name] ;` at `n`, if there is one.
fn body_end_len(p: &Parser<'_>, n: usize) -> Option<usize> {
    if !p.nth_at(n, Kind::End) {
        return None;
    }
    if p.nth_at(n + 1, Kind::Semicolon) {
        Some(2)
    } else if is_identifier(p.nth(n + 1)) && p.nth_at(n + 2, Kind::Semicolon) {
        Some(3)
    } else {
        None
    }
}

/// Tokens of a PSL directive or declaration through its `;`, balancing
/// parentheses, brackets and braces. Stops before `end` or a unit boundary.
pub(super) fn skip_psl(p: &mut Parser<'_>) {
    let mut depth = 0usize;
    while let Some(k) = p.current() {
        if depth == 0 && (p.at(Kind::End) || at_hard_boundary(p)) {
            break;
        }
        match k {
            Kind::LeftParen | Kind::LeftBracket | Kind::LeftBrace => depth += 1,
            Kind::RightParen | Kind::RightBracket | Kind::RightBrace => {
                depth = depth.saturating_sub(1)
            }
            _ => {}
        }
        if k == Kind::Semicolon && depth == 0 {
            p.bump();
            break;
        }
        p.bump_quiet();
    }
}

/// PSL keywords that begin a property and are identifiers in VHDL.
const PSL_OPERATORS: &[&str] = &[
    "always",
    "never",
    "eventually",
    "next_a",
    "next_e",
    "next_event",
    "next_event_a",
    "next_event_e",
    "forall",
];

/// Whether the `assert` at the cursor begins a PSL assertion rather than a
/// VHDL concurrent assertion. Looks up to the statement's `;` for tokens that
/// no VHDL expression contains: braces, `until`, `next`, `strong`, suffix
/// implication (`|->`, `|=>`) and repetition operators, a clock `@`, a `|`
/// outside parentheses, or two operands without an operator between them such as
/// `always p` or `a before b`.
fn at_psl_assertion(p: &Parser<'_>) -> bool {
    use Kind::*;
    let mut parens = 0usize;
    let mut external = 0usize;
    // `assert always ...`, `assert never ...`: a PSL keyword begins the property.
    if p.nth_at(1, Identifier)
        && PSL_OPERATORS
            .iter()
            .any(|w| p.nth_text(1).eq_ignore_ascii_case(w))
    {
        return true;
    }
    let mut previous = Assert;
    let mut n = 1;
    while let Some(k) = p.nth(n) {
        let next = p.nth(n + 1);
        match k {
            Semicolon | End | Begin | Is => return false,
            LeftBrace | RightBrace | Until | Next | Strong | Property | Sequence => return true,
            // `|->` and `|=>`; a `|` alone separates choices inside parentheses.
            Bar if parens == 0
                || next == Some(Arrow)
                || (next == Some(Minus) && p.nth_at(n + 2, Greater)) =>
            {
                return true;
            }
            Minus if next == Some(Greater) => return true,
            LeftBracket if matches!(next, Some(Star | Plus | Equal | Minus)) => return true,
            At if external == 0 => return true,
            Identifier | ExtendedIdentifier
                if matches!(
                    previous,
                    Identifier
                        | ExtendedIdentifier
                        | RightParen
                        | CharacterLiteral
                        | StringLiteral
                        | BitStringLiteral
                ) =>
            {
                return true;
            }
            DoubleLess => external += 1,
            DoubleGreater => external = external.saturating_sub(1),
            LeftParen => parens += 1,
            RightParen => parens = parens.saturating_sub(1),
            _ => {}
        }
        previous = k;
        n += 1;
    }
    false
}
