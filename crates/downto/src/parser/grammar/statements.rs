//! Sequential statements (LRM 10) and the pieces concurrent statements share
//! with them: labels, closing clauses, waveforms, choices, conditional and
//! selected forms, statement recovery and the statement nesting limit.
use super::declarations::{Region, declarative_part};
use super::expressions::{aggregate_or_paren, discrete_range, expression};
use super::names::name;
use super::{at_hard_boundary, code, defining_name, is_identifier, same_designator};
use crate::Kind;
use crate::parser::core::{CompletedMarker, END_SLOTS, NESTING_LIMIT, Parser};
use crate::syntax::SyntaxKind;

/// `identifier :` at the cursor. Returns the label's spelling.
pub(super) fn label<'t>(p: &mut Parser<'t>) -> Option<&'t str> {
    if !(is_identifier(p.current()) && p.nth_at(1, Kind::Colon)) {
        return None;
    }
    let m = p.start();
    let text = defining_name(p, &[]);
    p.bump();
    m.complete(p, SyntaxKind::Label);
    text
}

/// Reserved words after `end` that close a construct no statement can own.
const UNIT_CLOSERS: &[Kind] = &[
    Kind::Entity,
    Kind::Architecture,
    Kind::Package,
    Kind::Configuration,
    Kind::Context,
    Kind::Function,
    Kind::Procedure,
];

/// The construct that `end keyword` closes: statements and block or component
/// configurations.
fn closed_construct(keyword: Option<Kind>) -> Option<Kind> {
    match keyword? {
        Kind::Postponed => Some(Kind::Process),
        k @ (Kind::Process
        | Kind::Block
        | Kind::Generate
        | Kind::If
        | Kind::Case
        | Kind::Loop
        | Kind::For) => Some(k),
        _ => None,
    }
}

/// Row slot of a construct that `end` can close.
fn end_slot(kind: Kind) -> usize {
    match kind {
        Kind::Process => 0,
        Kind::Block => 1,
        Kind::Generate => 2,
        Kind::If => 3,
        Kind::Case => 4,
        Kind::Loop => 5,
        Kind::For => 6,
        _ => unreachable!("not a closable construct: {kind:?}"),
    }
}

/// Slot of the next design unit boundary: `library`, or `end` followed by a
/// reserved word that only a design unit or subprogram can own.
const BOUNDARY_SLOT: usize = END_SLOTS - 1;

/// Position meaning "none ahead".
const NONE_AHEAD: u32 = u32::MAX;

/// For every significant token, where the next `end` of each closable
/// construct and the next unit boundary sit, from one backward pass.
fn ends_ahead(p: &Parser<'_>) -> Vec<[u32; END_SLOTS]> {
    let len = p.significant_len();
    let mut rows = vec![[NONE_AHEAD; END_SLOTS]; len + 1];
    for i in (0..len).rev() {
        let mut row = rows[i + 1];
        match p.kind_at(i) {
            Some(Kind::Library) => row[BOUNDARY_SLOT] = i as u32,
            Some(Kind::End) => {
                let next = p.kind_at(i + 1);
                if let Some(k) = closed_construct(next) {
                    row[end_slot(k)] = i as u32;
                } else if next.is_some_and(|k| UNIT_CLOSERS.contains(&k)) {
                    row[BOUNDARY_SLOT] = i as u32;
                }
            }
            _ => {}
        }
        #[cfg(test)]
        tests::count_step();
        rows[i] = row;
    }
    rows
}

/// `end keyword` closing a construct that is not open anywhere, while the
/// innermost open construct still finds its own `end` later. Otherwise the
/// `end` is taken as the innermost construct's, with a mismatched keyword.
///
/// "Later" means before an `end` of another open construct and before a unit
/// boundary. The answer comes from a table of the next `end` of each kind,
/// so every query costs one step per open construct.
pub(super) fn at_stray_end(p: &Parser<'_>) -> bool {
    if !p.at(Kind::End) || closed_construct(p.nth(1)).is_none_or(|k| p.open.contains(&k)) {
        return false;
    }
    let Some(&own) = p.open.last() else {
        return true;
    };
    let rows = p.ends_ahead.get_or_init(|| ends_ahead(p));
    let Some(row) = rows.get(p.position() + 2) else {
        return false;
    };
    let mine = row[end_slot(own)];
    let mut first_other = row[BOUNDARY_SLOT];
    for &k in &p.open {
        #[cfg(test)]
        tests::count_step();
        if k != own {
            first_other = first_other.min(row[end_slot(k)]);
        }
    }
    let answer = mine != NONE_AHEAD && mine < first_other;
    #[cfg(test)]
    tests::check_against_scan(p, own, answer);
    answer
}

/// Report and skip a stray `end keyword [label] ;` inside a statement list.
pub(super) fn stray_end(p: &mut Parser<'_>, message: &'static str) {
    p.error_token(code::SYNTAX, message);
    let e = p.start();
    p.bump_quiet();
    p.bump_quiet();
    if p.at(Kind::Process) {
        p.bump_quiet();
    }
    if is_identifier(p.current()) {
        p.bump_quiet();
    }
    p.eat(Kind::Semicolon);
    e.complete(p, SyntaxKind::Error);
}

fn end_message(keyword: Kind) -> &'static str {
    match keyword {
        Kind::If => "expected 'end if'",
        Kind::Case => "expected 'end case'",
        Kind::Loop => "expected 'end loop'",
        Kind::Process | Kind::Postponed => "expected 'end process'",
        Kind::Block => "expected 'end block'",
        Kind::Generate => "expected 'end generate'",
        Kind::For => "expected 'end for'",
        _ => "expected 'end'",
    }
}

/// `end [name] ;` directly followed by the end of input or another design
/// unit closes the enclosing design unit, not a statement.
pub(super) fn closes_unit(p: &Parser<'_>) -> bool {
    let after = match (p.nth(1), p.nth(2)) {
        (Some(Kind::Semicolon), _) => 2,
        (k, Some(Kind::Semicolon)) if is_identifier(k) => 3,
        _ => return false,
    };
    match p.nth(after) {
        None | Some(Kind::Library | Kind::Use | Kind::Context) => true,
        Some(Kind::Entity | Kind::Architecture | Kind::Package | Kind::Configuration) => {
            is_identifier(p.nth(after + 1)) || p.nth_at(after + 1, Kind::Body)
        }
        _ => false,
    }
}

/// `end keywords [label] ;` closing the innermost entry of `p.open`. An `end`
/// that closes an enclosing construct is left to it, with this one reported
/// as unclosed. A different closing label is reported and the statement kept.
pub(super) fn end_statement(p: &mut Parser<'_>, keywords: &[Kind], label: Option<&str>) {
    let own = closed_construct(keywords.first().copied());
    if p.at(Kind::End) {
        let next = p.nth(1);
        let enclosing = &p.open[..p.open.len().saturating_sub(1)];
        let other = closed_construct(next).filter(|&k| Some(k) != own);
        if next.is_some_and(|k| UNIT_CLOSERS.contains(&k))
            || other.is_some_and(|k| enclosing.contains(&k))
            || closes_unit(p)
        {
            p.error(code::SYNTAX, end_message(keywords[0]));
            p.missing_token(Kind::End);
            for &k in keywords.iter().filter(|&&k| k != Kind::Postponed) {
                p.missing_token(k);
            }
            p.missing_token(Kind::Semicolon);
            return;
        }
    }
    if !p.expect(Kind::End, end_message(keywords[0])) {
        for &k in keywords.iter().filter(|&&k| k != Kind::Postponed) {
            p.missing_token(k);
        }
        p.missing_token(Kind::Semicolon);
        return;
    }
    let mut keywords = keywords;
    if keywords.first() == Some(&Kind::Postponed) {
        p.eat(Kind::Postponed);
        keywords = &keywords[1..];
    } else if keywords.first() == Some(&Kind::Process) && p.at(Kind::Postponed) {
        p.error_token(
            code::SYNTAX,
            "only a postponed process ends with 'end postponed process'",
        );
        let e = p.start();
        p.bump();
        e.complete(p, SyntaxKind::Error);
    }
    if keywords == [Kind::Case, Kind::Question] && p.at(Kind::Case) && !p.nth_at(1, Kind::Question)
    {
        p.bump();
        p.error(
            code::SYNTAX,
            "a matching case statement ends with 'end case?'",
        );
        p.missing_token(Kind::Question);
    } else if p.at(keywords[0]) {
        for &k in keywords {
            p.expect(k, "expected the closing reserved word");
        }
        if keywords == [Kind::Case] && p.at(Kind::Question) {
            p.error_token(
                code::SYNTAX,
                "only a matching case statement ends with 'end case?'",
            );
            let e = p.start();
            p.bump();
            e.complete(p, SyntaxKind::Error);
        }
    } else if closed_construct(p.current()).is_some()
        || p.current().is_some_and(|k| UNIT_CLOSERS.contains(&k))
    {
        p.error_token(
            code::SYNTAX,
            "closing reserved word does not match the construct",
        );
        let e = p.start();
        p.bump();
        e.complete(p, SyntaxKind::Error);
    } else {
        for &k in keywords {
            p.expect(k, "expected the closing reserved word");
        }
    }
    if keywords == [Kind::For] && is_identifier(p.current()) {
        // Block and component configurations have no closing name.
        p.error_token(code::SYNTAX, "'end for' takes no name");
        let c = p.start();
        p.bump();
        c.complete(p, SyntaxKind::ClosingName);
    } else {
        closing_label(p, label);
    }
    end_of_statement(p, "expected ';'");
}

/// Optional repeated label after `end` and its reserved words.
pub(super) fn closing_label(p: &mut Parser<'_>, label: Option<&str>) {
    if !is_identifier(p.current()) {
        return;
    }
    let range = p.current_range();
    let text = p.nth_text(0);
    let m = p.start();
    p.bump();
    m.complete(p, SyntaxKind::ClosingName);
    match label {
        Some(label) if !same_designator(label, text) => p.report_always(
            code::CLOSING_NAME,
            "closing label differs from the statement label",
            range,
        ),
        None => p.report_always(
            code::CLOSING_NAME,
            "closing label without a statement label",
            range,
        ),
        _ => {}
    }
}

/// A token at which a statement can begin, used to stop skipping.
pub(super) fn at_statement_start(p: &Parser<'_>) -> bool {
    use Kind::*;
    match p.current() {
        Some(
            Wait | Assert | Report | If | Case | Loop | While | For | Next | Exit | Return | Null
            | With | Process | Block | Postponed | End | Begin,
        ) => true,
        Some(Identifier | ExtendedIdentifier) => {
            p.nth_at(1, Colon) || p.nth_at(1, LessEqual) || p.nth_at(1, Assign)
        }
        _ => false,
    }
}

/// The terminating `;` of a statement. Unexpected tokens before it become one
/// error node; a statement start or `end` ends the statement without it.
pub(super) fn end_of_statement(p: &mut Parser<'_>, message: &'static str) {
    if p.eat(Kind::Semicolon) {
        return;
    }
    if p.at_end()
        || at_statement_start(p)
        || at_hard_boundary(p)
        || p.at_any(&[Kind::Elsif, Kind::Else, Kind::When])
    {
        p.expect(Kind::Semicolon, message);
        return;
    }
    p.error_token(code::SYNTAX, message);
    let e = p.start();
    let mut parens = 0usize;
    while let Some(k) = p.current() {
        if k == Kind::Semicolon || (parens == 0 && (at_statement_start(p) || at_hard_boundary(p))) {
            break;
        }
        match k {
            Kind::LeftParen => parens += 1,
            Kind::RightParen => parens = parens.saturating_sub(1),
            _ => {}
        }
        p.bump_quiet();
    }
    e.complete(p, SyntaxKind::Error);
    if !p.eat(Kind::Semicolon) {
        p.missing_token(Kind::Semicolon);
    }
}

/// Enter a nested statement. At the nesting limit, report DT0104 once and
/// skip the statement with everything nested in it into one error node.
pub(super) fn enter_statement(p: &mut Parser<'_>) -> bool {
    if p.depth < NESTING_LIMIT {
        p.depth += 1;
        return true;
    }
    let range = p.current_range();
    p.report(code::NESTING, "nesting limit exceeded", range);
    let e = p.start();
    skip_nested(p);
    e.complete(p, SyntaxKind::Error);
    false
}

/// Skip one statement at a statement start, counting the compound statements
/// it opens and the `end`s that close them. Iterative, so unbounded nesting
/// cannot exhaust the stack.
fn skip_nested(p: &mut Parser<'_>) {
    use Kind::*;
    let mut open = 0usize;
    loop {
        if is_identifier(p.current()) && p.nth_at(1, Colon) {
            p.bump_quiet();
            p.bump_quiet();
        }
        p.eat(Postponed);
        match p.current() {
            None => break,
            Some(If) => {
                open += 1;
                skip_through(p, &[Then, Generate]);
            }
            Some(Case) => {
                open += 1;
                skip_through(p, &[Is, Generate]);
            }
            Some(Loop | While | For) => {
                open += 1;
                skip_through(p, &[Loop, Generate]);
            }
            Some(Process | Block) => {
                open += 1;
                skip_through(p, &[Begin]);
            }
            Some(Elsif | Else | When) if open > 0 => skip_through(p, &[Then, Generate, Arrow]),
            Some(End) if open == 0 => break,
            Some(End) => {
                if closed_construct(p.nth(1)).is_some_and(|k| k != For) {
                    open -= 1;
                }
                skip_through(p, &[]);
            }
            Some(Begin) => p.bump_quiet(),
            Some(_) => skip_through(p, &[]),
        }
        if open == 0 || p.at_end() || at_hard_boundary(p) {
            break;
        }
    }
}

/// Consume tokens through the first of `terms` or a semicolon, stopping
/// before a design unit boundary.
fn skip_through(p: &mut Parser<'_>, terms: &[Kind]) {
    while let Some(k) = p.current() {
        if at_hard_boundary(p) {
            return;
        }
        p.bump_quiet();
        if k == Kind::Semicolon || terms.contains(&k) {
            return;
        }
    }
}

/// The reserved word that ends the header of the compound statement at the
/// cursor: `then`, `is`, `loop` or `generate`, or None at a `;` first.
pub(super) fn header_keyword(p: &Parser<'_>) -> Option<Kind> {
    let mut parens = 0usize;
    let mut n = 0;
    while let Some(k) = p.nth(n) {
        match k {
            Kind::LeftParen => parens += 1,
            Kind::RightParen => parens = parens.saturating_sub(1),
            Kind::Then | Kind::Is | Kind::Loop | Kind::Generate if parens == 0 => {
                return Some(k);
            }
            Kind::Semicolon | Kind::Begin | Kind::End => return None,
            _ => {}
        }
        n += 1;
    }
    None
}

/// Report a statement that belongs to the other kind of statement part once
/// and skip it with everything nested in it.
pub(super) fn misplaced_statement(p: &mut Parser<'_>, message: &'static str) -> SyntaxKind {
    p.error_token(code::SYNTAX, message);
    skip_nested(p);
    SyntaxKind::Error
}

/// A statement keyword or a name that begins a sequential statement.
fn starts_sequential(p: &Parser<'_>) -> bool {
    use Kind::*;
    p.at_any(&[
        Wait,
        Assert,
        Report,
        If,
        Case,
        Loop,
        While,
        For,
        Next,
        Exit,
        Return,
        Null,
        With,
        Identifier,
        ExtendedIdentifier,
        LeftParen,
        DoubleLess,
    ])
}

/// Sequential statements up to `end`, one of `stops` or a unit boundary.
pub(super) fn sequence_of_statements(p: &mut Parser<'_>, stops: &[Kind]) {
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
        sequential_statement(p);
        p.leave();
    }
    m.complete(p, SyntaxKind::SequentialStatements);
}

fn sequential_statement(p: &mut Parser<'_>) {
    if starts_sequential(p) {
        p.synchronized();
    }
    let m = p.start();
    let label = label(p);
    let concurrent = match p.current() {
        Some(Kind::Process | Kind::Block | Kind::Postponed) => true,
        Some(Kind::If | Kind::For | Kind::Case) => header_keyword(p) == Some(Kind::Generate),
        _ => false,
    };
    let kind = match p.current() {
        _ if concurrent => misplaced_statement(
            p,
            "a concurrent statement is not allowed in a sequence of statements",
        ),
        Some(Kind::Wait) => wait_statement(p),
        Some(Kind::Assert) => {
            assertion(p);
            end_of_statement(p, "expected ';'");
            SyntaxKind::AssertionStatement
        }
        Some(Kind::Report) => {
            p.bump();
            expression(p);
            if p.eat(Kind::Severity) {
                expression(p);
            }
            end_of_statement(p, "expected ';'");
            SyntaxKind::ReportStatement
        }
        Some(Kind::If) => if_statement(p, label),
        Some(Kind::Case) => case_statement(p, label),
        Some(Kind::While | Kind::For | Kind::Loop) => loop_statement(p, label),
        Some(Kind::Next | Kind::Exit) => next_or_exit(p),
        Some(Kind::Return) => {
            p.bump();
            if !p.at_any(&[Kind::Semicolon, Kind::End]) {
                expression(p);
            }
            end_of_statement(p, "expected ';'");
            SyntaxKind::ReturnStatement
        }
        Some(Kind::Null) => {
            p.bump();
            end_of_statement(p, "expected ';'");
            SyntaxKind::NullStatement
        }
        Some(Kind::With) => selected_assignment(p, false),
        Some(Kind::Identifier | Kind::ExtendedIdentifier | Kind::LeftParen | Kind::DoubleLess) => {
            name_statement(p)
        }
        _ => {
            p.error_token(code::SYNTAX, "expected a sequential statement");
            skip_statement(p);
            SyntaxKind::Error
        }
    };
    m.complete(p, kind);
}

/// Skip an unrecognized statement through its `;` or up to the next
/// statement start. Consumes at least one token.
pub(super) fn skip_statement(p: &mut Parser<'_>) {
    loop {
        let semicolon = p.at(Kind::Semicolon);
        p.bump_quiet();
        if semicolon || p.at_end() || at_statement_start(p) || at_hard_boundary(p) {
            break;
        }
    }
}

/// `wait [on sensitivity_list] [until condition] [for time] ;`
fn wait_statement(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump();
    if p.at(Kind::On) {
        let c = p.start();
        p.bump();
        sensitivity_list(p);
        c.complete(p, SyntaxKind::SensitivityClause);
    }
    if p.at(Kind::Until) {
        let c = p.start();
        p.bump();
        expression(p);
        c.complete(p, SyntaxKind::ConditionClause);
    }
    if p.at(Kind::For) {
        let c = p.start();
        p.bump();
        expression(p);
        c.complete(p, SyntaxKind::TimeoutClause);
    }
    end_of_statement(p, "expected ';'");
    SyntaxKind::WaitStatement
}

/// `name {, name}`
pub(super) fn sensitivity_list(p: &mut Parser<'_>) {
    let m = p.start();
    loop {
        name(p);
        if !p.eat(Kind::Comma) {
            break;
        }
    }
    m.complete(p, SyntaxKind::SensitivityList);
}

/// `assert condition [report expression] [severity expression]`
pub(super) fn assertion(p: &mut Parser<'_>) {
    p.bump();
    expression(p);
    if p.eat(Kind::Report) {
        expression(p);
    }
    if p.eat(Kind::Severity) {
        expression(p);
    }
}

/// `if`, then `elsif` and `else` branches, `end if [label] ;`
fn if_statement(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::If);
    loop {
        let b = p.start();
        let otherwise = p.at(Kind::Else);
        p.bump();
        if !otherwise {
            expression(p);
            p.expect(Kind::Then, "expected 'then'");
        }
        let stops: &[Kind] = if otherwise {
            &[]
        } else {
            &[Kind::Elsif, Kind::Else]
        };
        sequence_of_statements(p, stops);
        b.complete(p, SyntaxKind::IfBranch);
        if otherwise || !p.at_any(&[Kind::Elsif, Kind::Else]) {
            break;
        }
    }
    end_statement(p, &[Kind::If], label);
    p.open.pop();
    SyntaxKind::IfStatement
}

/// `case [?] expression is alternatives end case [?] [label] ;`
fn case_statement(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::Case);
    p.bump();
    let matching = p.eat(Kind::Question);
    expression(p);
    p.expect(Kind::Is, "expected 'is'");
    if !p.at(Kind::When) {
        p.error(code::SYNTAX, "expected 'when'");
    }
    while p.at(Kind::When) {
        p.synchronized();
        let a = p.start();
        p.bump();
        choices(p);
        p.expect(Kind::Arrow, "expected '=>'");
        sequence_of_statements(p, &[Kind::When]);
        a.complete(p, SyntaxKind::CaseStatementAlternative);
    }
    let keywords: &[Kind] = if matching {
        &[Kind::Case, Kind::Question]
    } else {
        &[Kind::Case]
    };
    end_statement(p, keywords, label);
    p.open.pop();
    SyntaxKind::CaseStatement
}

/// `choice { | choice }` where a choice is an expression, a discrete range,
/// an element name or `others`.
pub(super) fn choices(p: &mut Parser<'_>) {
    let m = p.start();
    loop {
        if !p.eat(Kind::Others) {
            discrete_range(p);
        }
        if !p.eat(Kind::Bar) {
            break;
        }
    }
    m.complete(p, SyntaxKind::Choices);
}

/// `[while condition | for parameter_specification] loop ... end loop [label] ;`
fn loop_statement(p: &mut Parser<'_>, label: Option<&str>) -> SyntaxKind {
    p.open.push(Kind::Loop);
    if p.at_any(&[Kind::While, Kind::For]) {
        let s = p.start();
        if p.eat(Kind::While) {
            expression(p);
        } else {
            p.bump();
            parameter_specification(p);
        }
        s.complete(p, SyntaxKind::IterationScheme);
    }
    p.expect(Kind::Loop, "expected 'loop'");
    sequence_of_statements(p, &[]);
    end_statement(p, &[Kind::Loop], label);
    p.open.pop();
    SyntaxKind::LoopStatement
}

/// `identifier in discrete_range`
pub(super) fn parameter_specification(p: &mut Parser<'_>) {
    let m = p.start();
    defining_name(p, &[Kind::In]);
    p.expect(Kind::In, "expected 'in'");
    discrete_range(p);
    m.complete(p, SyntaxKind::ParameterSpecification);
}

/// `next|exit [loop_label] [when condition] ;`
fn next_or_exit(p: &mut Parser<'_>) -> SyntaxKind {
    let kind = if p.at(Kind::Next) {
        SyntaxKind::NextStatement
    } else {
        SyntaxKind::ExitStatement
    };
    p.bump();
    if is_identifier(p.current()) {
        let n = p.start();
        p.bump();
        n.complete(p, SyntaxKind::SimpleName);
    }
    if p.eat(Kind::When) {
        expression(p);
    }
    end_of_statement(p, "expected ';'");
    kind
}

/// A name or aggregate on the left of `<=` or `:=`.
pub(super) fn target(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if p.at(Kind::LeftParen) {
        aggregate_or_paren(p)
    } else {
        name(p)
    }
}

/// Signal or variable assignment, or a procedure call.
fn name_statement(p: &mut Parser<'_>) -> SyntaxKind {
    let aggregate = p.at(Kind::LeftParen);
    target(p);
    match p.current() {
        Some(Kind::LessEqual) => signal_assignment(p),
        Some(Kind::Assign) => {
            p.bump();
            let kind = if expression_or_conditional(p) {
                SyntaxKind::ConditionalVariableAssignment
            } else {
                SyntaxKind::SimpleVariableAssignment
            };
            end_of_statement(p, "expected ';'");
            kind
        }
        _ if aggregate => {
            p.error(code::SYNTAX, "expected '<=' or ':='");
            end_of_statement(p, "expected '<=' or ':='");
            SyntaxKind::Error
        }
        _ => {
            end_of_statement(p, "expected '<=', ':=' or ';'");
            SyntaxKind::ProcedureCallStatement
        }
    }
}

/// After the target: `<= [delay] waveform`, conditional waveforms, `force`
/// or `release`.
fn signal_assignment(p: &mut Parser<'_>) -> SyntaxKind {
    p.bump();
    let kind = if p.eat(Kind::Force) {
        force_mode(p);
        if expression_or_conditional(p) {
            SyntaxKind::ConditionalForceAssignment
        } else {
            SyntaxKind::SimpleForceAssignment
        }
    } else if p.eat(Kind::Release) {
        force_mode(p);
        SyntaxKind::SimpleReleaseAssignment
    } else {
        delay_mechanism(p);
        if waveform_or_conditional(p) {
            SyntaxKind::ConditionalSignalAssignment
        } else {
            SyntaxKind::SimpleSignalAssignment
        }
    };
    end_of_statement(p, "expected ';'");
    kind
}

/// `in` or `out` after `force` or `release`.
fn force_mode(p: &mut Parser<'_>) {
    if p.at_any(&[Kind::In, Kind::Out]) {
        p.bump();
    }
}

/// `transport | [reject time] inertial`, if present.
pub(super) fn delay_mechanism(p: &mut Parser<'_>) {
    if !p.at_any(&[Kind::Transport, Kind::Reject, Kind::Inertial]) {
        return;
    }
    let m = p.start();
    if p.eat(Kind::Reject) {
        expression(p);
        p.expect(Kind::Inertial, "expected 'inertial'");
    } else {
        p.bump();
    }
    m.complete(p, SyntaxKind::DelayMechanism);
}

/// `unaffected` or `element {, element}` with `expression [after time]`.
pub(super) fn waveform(p: &mut Parser<'_>) {
    let m = p.start();
    if !p.eat(Kind::Unaffected) {
        loop {
            let e = p.start();
            expression(p);
            if p.eat(Kind::After) {
                expression(p);
            }
            e.complete(p, SyntaxKind::WaveformElement);
            if !p.eat(Kind::Comma) {
                break;
            }
        }
    }
    m.complete(p, SyntaxKind::Waveform);
}

/// A waveform, or conditional waveforms when `when` follows it. Returns
/// whether the form is conditional.
pub(super) fn waveform_or_conditional(p: &mut Parser<'_>) -> bool {
    conditional(
        p,
        waveform,
        SyntaxKind::ConditionalWaveform,
        SyntaxKind::ConditionalWaveforms,
    )
}

/// An expression, or conditional expressions when `when` follows it.
fn expression_or_conditional(p: &mut Parser<'_>) -> bool {
    conditional(
        p,
        |p| {
            expression(p);
        },
        SyntaxKind::ConditionalExpression,
        SyntaxKind::ConditionalExpressions,
    )
}

/// `value when condition {else value when condition} [else value]`
fn conditional(
    p: &mut Parser<'_>,
    value: fn(&mut Parser<'_>),
    item: SyntaxKind,
    list: SyntaxKind,
) -> bool {
    let outer = p.start();
    let first = p.start();
    value(p);
    if !p.at(Kind::When) {
        first.abandon(p);
        outer.abandon(p);
        return false;
    }
    p.bump();
    expression(p);
    first.complete(p, item);
    while p.eat(Kind::Else) {
        let c = p.start();
        value(p);
        let more = p.eat(Kind::When);
        if more {
            expression(p);
        }
        c.complete(p, item);
        if !more {
            break;
        }
    }
    outer.complete(p, list);
    true
}

/// `with expression select [?] target <= ...` or `... := ...`, sequential or
/// concurrent.
pub(super) fn selected_assignment(p: &mut Parser<'_>, concurrent: bool) -> SyntaxKind {
    p.bump();
    expression(p);
    p.expect(Kind::Select, "expected 'select'");
    p.eat(Kind::Question);
    target(p);
    if p.at(Kind::Assign) && !concurrent {
        p.bump();
        selected(p, false);
        end_of_statement(p, "expected ';'");
        return SyntaxKind::SelectedVariableAssignment;
    }
    p.expect(Kind::LessEqual, "expected '<='");
    let kind = if concurrent {
        p.eat(Kind::Guarded);
        delay_mechanism(p);
        selected(p, true);
        SyntaxKind::ConcurrentSelectedSignalAssignment
    } else if p.eat(Kind::Force) {
        force_mode(p);
        selected(p, false);
        SyntaxKind::SelectedForceAssignment
    } else {
        delay_mechanism(p);
        selected(p, true);
        SyntaxKind::SelectedSignalAssignment
    };
    end_of_statement(p, "expected ';'");
    kind
}

/// `value when choices {, value when choices}`
fn selected(p: &mut Parser<'_>, waveforms: bool) {
    let m = p.start();
    loop {
        let e = p.start();
        if waveforms {
            waveform(p);
        } else {
            expression(p);
        }
        p.expect(Kind::When, "expected 'when'");
        choices(p);
        let kind = if waveforms {
            SyntaxKind::SelectedWaveform
        } else {
            SyntaxKind::SelectedExpression
        };
        e.complete(p, kind);
        if !p.eat(Kind::Comma) {
            break;
        }
    }
    let kind = if waveforms {
        SyntaxKind::SelectedWaveforms
    } else {
        SyntaxKind::SelectedExpressions
    };
    m.complete(p, kind);
}

/// The declarative part and sequential statements of a process.
pub(super) fn process_body(p: &mut Parser<'_>) {
    declarative_part(p, Region::Subprogram);
    p.expect(Kind::Begin, "expected 'begin'");
    sequence_of_statements(p, &[]);
}

#[cfg(test)]
mod tests;
