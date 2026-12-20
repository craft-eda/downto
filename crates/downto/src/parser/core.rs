//! Token cursor, event markers and tree building.
//!
//! Grammar functions never build nodes directly. They record start, token and
//! finish events through markers. A completed marker can later be wrapped by a
//! new parent with [`CompletedMarker::precede`], which keeps left-recursive
//! constructs such as operator chains and name suffixes iterative. Trivia is
//! attached while the events are replayed: a node starts at its first
//! significant token and trailing trivia belongs to the enclosing node.
use crate::syntax::{GreenBuilder, GreenNode, SyntaxKind};
use crate::{Diagnostic, Kind, SourceId, Span, Token};
use std::cell::OnceCell;
use std::ops::Range;
use std::sync::Arc;

/// Maximum nesting of parenthesized constructs and nested declarative regions.
pub(crate) const NESTING_LIMIT: usize = 63;

enum Event {
    /// `kind` is None for an abandoned marker.
    Start {
        kind: Option<SyntaxKind>,
        forward_parent: Option<usize>,
    },
    Finish,
    Token,
    Missing(Kind),
}

/// Entries of a `Parser::ends_ahead` row: seven closable constructs and the
/// next design unit boundary.
pub(crate) const END_SLOTS: usize = 8;

pub(crate) struct Parser<'t> {
    text: &'t str,
    source: SourceId,
    tokens: &'t [Token],
    /// Raw indices of significant tokens.
    significant: Vec<usize>,
    pos: usize,
    /// Raw tokens covered by a lexical diagnostic.
    malformed: Vec<bool>,
    events: Vec<Event>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    /// Set after a syntax error and cleared at the next synchronization point,
    /// so that one root cause yields one diagnostic.
    quiet: bool,
    pub(crate) depth: usize,
    /// Closing reserved words of the statements and configurations being
    /// parsed, innermost last, so a misplaced `end` can be left to its owner.
    pub(crate) open: Vec<Kind>,
    /// For each significant token, the position of the next `end` closing each
    /// kind of statement or configuration, and of the next design unit
    /// boundary. Built in one backward pass on the first stray-end query.
    pub(crate) ends_ahead: OnceCell<Vec<[u32; END_SLOTS]>>,
}

pub(crate) struct Marker {
    pos: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct CompletedMarker {
    pos: usize,
    kind: SyntaxKind,
}

impl Marker {
    pub(crate) fn complete(self, p: &mut Parser<'_>, kind: SyntaxKind) -> CompletedMarker {
        match &mut p.events[self.pos] {
            Event::Start { kind: k, .. } => *k = Some(kind),
            _ => unreachable!("marker points at a start event"),
        }
        p.events.push(Event::Finish);
        CompletedMarker {
            pos: self.pos,
            kind,
        }
    }
    pub(crate) fn abandon(self, p: &mut Parser<'_>) {
        if self.pos == p.events.len() - 1 {
            p.events.pop();
        }
    }
}

impl CompletedMarker {
    /// Start a new node that will become the parent of this one.
    pub(crate) fn precede(self, p: &mut Parser<'_>) -> Marker {
        let m = p.start();
        match &mut p.events[self.pos] {
            Event::Start { forward_parent, .. } => *forward_parent = Some(m.pos),
            _ => unreachable!("completed marker points at a start event"),
        }
        m
    }
    pub(crate) fn kind(self) -> SyntaxKind {
        self.kind
    }
}

impl<'t> Parser<'t> {
    pub(crate) fn new(
        text: &'t str,
        source: SourceId,
        tokens: &'t [Token],
        diagnostics: &[Diagnostic],
    ) -> Self {
        let mut malformed = vec![false; tokens.len()];
        for d in diagnostics {
            let i = tokens.partition_point(|t| t.span.range.end <= d.span.range.start);
            if let Some(flag) = malformed.get_mut(i) {
                *flag = true;
            }
        }
        let significant = tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.kind.is_trivia())
            .map(|(i, _)| i)
            .collect();
        Parser {
            text,
            source,
            tokens,
            significant,
            pos: 0,
            malformed,
            events: Vec::new(),
            diagnostics: Vec::new(),
            quiet: false,
            depth: 0,
            open: Vec::new(),
            ends_ahead: OnceCell::new(),
        }
    }

    // ---- Lookahead ----

    /// Raw index of the significant token at absolute index `i`. Every token
    /// read goes through here, so test builds count each one as a lookahead
    /// step and any super-linear lookahead exceeds the step budget.
    fn raw(&self, i: usize) -> Option<usize> {
        #[cfg(test)]
        steps::count();
        self.significant.get(i).copied()
    }
    /// Index of the cursor among the significant tokens.
    pub(crate) fn position(&self) -> usize {
        self.pos
    }
    /// Number of significant tokens.
    pub(crate) fn significant_len(&self) -> usize {
        self.significant.len()
    }
    /// Kind of the significant token at absolute index `i`.
    pub(crate) fn kind_at(&self, i: usize) -> Option<Kind> {
        self.raw(i).map(|t| self.tokens[t].kind)
    }
    pub(crate) fn nth(&self, n: usize) -> Option<Kind> {
        self.kind_at(self.pos + n)
    }
    pub(crate) fn current(&self) -> Option<Kind> {
        self.nth(0)
    }
    pub(crate) fn at(&self, kind: Kind) -> bool {
        self.current() == Some(kind)
    }
    pub(crate) fn nth_at(&self, n: usize, kind: Kind) -> bool {
        self.nth(n) == Some(kind)
    }
    pub(crate) fn at_any(&self, kinds: &[Kind]) -> bool {
        self.current().is_some_and(|k| kinds.contains(&k))
    }
    pub(crate) fn at_end(&self) -> bool {
        self.pos >= self.significant.len()
    }
    /// Spelling of the nth significant token ahead.
    pub(crate) fn nth_text(&self, n: usize) -> &'t str {
        self.raw(self.pos + n)
            .map_or("", |i| &self.text[self.tokens[i].span.range.clone()])
    }
    /// Byte range of the nth significant token ahead, or the end of input.
    pub(crate) fn nth_range(&self, n: usize) -> Range<usize> {
        self.raw(self.pos + n)
            .map_or(self.text.len()..self.text.len(), |i| {
                self.tokens[i].span.range.clone()
            })
    }
    pub(crate) fn current_range(&self) -> Range<usize> {
        self.nth_range(0)
    }
    /// End of the previous significant token.
    pub(crate) fn previous_end(&self) -> usize {
        match self.pos.checked_sub(1).and_then(|i| self.raw(i)) {
            Some(i) => self.tokens[i].span.range.end,
            None => 0,
        }
    }
    pub(crate) fn previous(&self) -> Option<Kind> {
        self.nth_back(0)
    }
    /// Kind of the significant token `n + 1` positions behind the cursor.
    pub(crate) fn nth_back(&self, n: usize) -> Option<Kind> {
        self.kind_at(self.pos.checked_sub(n + 1)?)
    }
    /// The current token already carries a lexical diagnostic.
    pub(crate) fn at_reported(&self) -> bool {
        self.raw(self.pos)
            .is_some_and(|i| self.malformed[i] || self.tokens[i].kind == Kind::Invalid)
    }
    /// The previous significant token carries a lexical diagnostic.
    fn previous_reported(&self) -> bool {
        self.pos
            .checked_sub(1)
            .and_then(|i| self.raw(i))
            .is_some_and(|raw| self.malformed[raw] || self.tokens[raw].kind == Kind::Invalid)
    }

    // ---- Events ----

    pub(crate) fn start(&mut self) -> Marker {
        let pos = self.events.len();
        self.events.push(Event::Start {
            kind: None,
            forward_parent: None,
        });
        Marker { pos }
    }
    pub(crate) fn bump(&mut self) {
        if self.at_end() {
            return;
        }
        if self.at(Kind::Semicolon) {
            self.quiet = false;
        }
        self.events.push(Event::Token);
        self.pos += 1;
    }
    pub(crate) fn eat(&mut self, kind: Kind) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }
    /// Consume `kind` or insert a zero-width marker and report `message`.
    pub(crate) fn expect(&mut self, kind: Kind, message: &'static str) -> bool {
        if self.eat(kind) {
            return true;
        }
        self.events.push(Event::Missing(kind));
        self.error("DT0101", message);
        false
    }
    /// Insert a zero-width marker without a diagnostic.
    pub(crate) fn missing_token(&mut self, kind: Kind) {
        self.events.push(Event::Missing(kind));
    }
    /// An empty node for an absent construct, with a diagnostic.
    pub(crate) fn missing(&mut self, message: &'static str) {
        let m = self.start();
        m.complete(self, SyntaxKind::Missing);
        self.error("DT0101", message);
    }

    // ---- Diagnostics ----

    /// Report something missing, zero-width at the end of the previous
    /// significant token, unless a lexical error at or just before this point
    /// or an earlier error in this construct already explains it.
    pub(crate) fn error(&mut self, code: &'static str, message: &'static str) {
        let at = if self.pos == 0 {
            self.current_range().start
        } else {
            self.previous_end()
        };
        let reported = self.at_reported() || self.previous_reported();
        self.push(code, message, at..at, reported);
    }
    /// Report covering the current token.
    pub(crate) fn error_token(&mut self, code: &'static str, message: &'static str) {
        let range = self.current_range();
        self.report(code, message, range);
    }
    pub(crate) fn report(
        &mut self,
        code: &'static str,
        message: &'static str,
        range: Range<usize>,
    ) {
        // A lexical error at or just before this position already explains it.
        let reported = range.start == self.current_range().start
            && (self.at_reported() || self.previous_reported());
        self.push(code, message, range, reported);
    }
    fn push(
        &mut self,
        code: &'static str,
        message: &'static str,
        range: Range<usize>,
        reported: bool,
    ) {
        if !self.quiet && !reported {
            self.diagnostics.push(Diagnostic {
                code,
                message,
                span: Span {
                    source: self.source,
                    range,
                },
            });
        }
        self.quiet = true;
    }
    /// Report regardless of earlier errors in the same construct.
    pub(crate) fn report_always(
        &mut self,
        code: &'static str,
        message: &'static str,
        range: Range<usize>,
    ) {
        self.diagnostics.push(Diagnostic {
            code,
            message,
            span: Span {
                source: self.source,
                range,
            },
        });
    }
    /// A recognized construct begins here. Errors are reported again.
    pub(crate) fn synchronized(&mut self) {
        self.quiet = false;
    }

    /// Enter a nested construct. Returns false, after reporting DT0104 and
    /// skipping one balanced construct into an error node, at the limit.
    pub(crate) fn enter(&mut self) -> bool {
        if self.depth < NESTING_LIMIT {
            self.depth += 1;
            return true;
        }
        let range = self.current_range();
        if !self.quiet {
            self.report_always("DT0104", "nesting limit exceeded", range);
        }
        self.quiet = true;
        let m = self.start();
        self.skip_balanced(&[Kind::Comma, Kind::Semicolon, Kind::RightParen]);
        m.complete(self, SyntaxKind::Error);
        false
    }
    pub(crate) fn leave(&mut self) {
        self.depth -= 1;
    }

    /// Consume tokens until one of `stop` at parenthesis depth zero. Always
    /// consumes at least one token unless at a stop token or the end.
    pub(crate) fn skip_balanced(&mut self, stop: &[Kind]) {
        let mut parens = 0usize;
        while let Some(k) = self.current() {
            if parens == 0 && stop.contains(&k) {
                break;
            }
            match k {
                Kind::LeftParen => parens += 1,
                Kind::RightParen => parens = parens.saturating_sub(1),
                _ => {}
            }
            let semicolon = k == Kind::Semicolon;
            self.bump_quiet();
            if semicolon && parens == 0 {
                break;
            }
        }
    }
    /// Consume without clearing the error state, even for a semicolon.
    pub(crate) fn bump_quiet(&mut self) {
        let quiet = self.quiet;
        self.bump();
        self.quiet = quiet;
    }

    // ---- Tree construction ----

    pub(crate) fn finish(self) -> (Arc<GreenNode>, Vec<Diagnostic>) {
        let Parser {
            tokens,
            text,
            mut events,
            diagnostics,
            ..
        } = self;
        let mut builder = GreenBuilder::default();
        let mut raw = 0;
        let mut open = 0usize;
        let flush = |builder: &mut GreenBuilder, raw: &mut usize| {
            while let Some(t) = tokens.get(*raw).filter(|t| t.kind.is_trivia()) {
                builder.token(t.kind, &text[t.span.range.clone()]);
                *raw += 1;
            }
        };
        let mut parents = Vec::new();
        for i in 0..events.len() {
            match std::mem::replace(&mut events[i], Event::Finish) {
                Event::Start {
                    kind,
                    forward_parent,
                } => {
                    let Some(kind) = kind else {
                        // Abandoned marker: emit nothing. Restore a harmless placeholder.
                        events[i] = Event::Start {
                            kind: None,
                            forward_parent: None,
                        };
                        continue;
                    };
                    parents.clear();
                    parents.push(kind);
                    let mut next = forward_parent;
                    while let Some(at) = next {
                        match std::mem::replace(
                            &mut events[at],
                            Event::Start {
                                kind: None,
                                forward_parent: None,
                            },
                        ) {
                            Event::Start {
                                kind,
                                forward_parent,
                            } => {
                                parents.extend(kind);
                                next = forward_parent;
                            }
                            _ => unreachable!("forward parent is a start event"),
                        }
                    }
                    for &kind in parents.iter().rev() {
                        // Missing constructs stay before the trivia, right
                        // after the previous significant token.
                        if open > 0 && kind != SyntaxKind::Missing {
                            flush(&mut builder, &mut raw);
                        }
                        builder.start_node(kind);
                        open += 1;
                    }
                }
                Event::Finish => {
                    if open == 1 {
                        while let Some(t) = tokens.get(raw) {
                            builder.token(t.kind, &text[t.span.range.clone()]);
                            raw += 1;
                        }
                    }
                    builder.finish_node();
                    open -= 1;
                }
                Event::Token => {
                    flush(&mut builder, &mut raw);
                    let t = &tokens[raw];
                    builder.token(t.kind, &text[t.span.range.clone()]);
                    raw += 1;
                }
                Event::Missing(kind) => {
                    builder.token(kind, "");
                }
            }
        }
        (builder.finish(), diagnostics)
    }
}

/// Lookahead step counting for test builds: every token read is one step, and
/// a parse fails at the first step over its budget, so a super-linear
/// lookahead fails quickly instead of running to completion.
#[cfg(test)]
pub(crate) mod steps {
    use std::cell::Cell;

    thread_local! {
        static STEPS: Cell<usize> = const { Cell::new(0) };
        static BUDGET: Cell<usize> = const { Cell::new(usize::MAX) };
    }

    pub(crate) fn count() {
        let steps = STEPS.with(|s| {
            let steps = s.get().saturating_add(1);
            s.set(steps);
            steps
        });
        let budget = BUDGET.with(Cell::get);
        assert!(steps <= budget, "more than {budget} lookahead steps");
    }

    /// Run `f` with a fresh count and `budget`, returning its result and the
    /// steps it took.
    pub(crate) fn measure<R>(budget: usize, f: impl FnOnce() -> R) -> (R, usize) {
        STEPS.with(|s| s.set(0));
        BUDGET.with(|b| b.set(budget));
        let result = f();
        BUDGET.with(|b| b.set(usize::MAX));
        (result, STEPS.with(Cell::get))
    }
}
