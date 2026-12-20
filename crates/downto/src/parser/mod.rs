//! Parsing into a lossless syntax tree, and the design unit index built from it.
//!
//! [`parse`] lexes a source, runs the recursive descent grammar in
//! [`grammar`] through the event builder in [`core`], and derives the unit
//! index and the checked declaration subset from the resulting tree.
mod core;
mod grammar;

use crate::syntax::ast::{self, AstNode, LibraryUnit};
use crate::syntax::{SyntaxNode, SyntaxToken};
use crate::{Diagnostic, Kind, Source, SourceId, Span, Token, lex};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Entity<'a> {
    pub name: &'a str,
    /// From the opening keyword through the semicolon, including interior trivia.
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UseClause {
    pub library: Name,
    pub package: Name,
    /// None imports all exported members.
    pub member: Option<Name>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    Decimal(u64),
    Name(Name),
    Apply { prefix: Name, argument: usize },
    Group(usize),
    Unary { op: Kind, operand: usize },
    Binary { op: Kind, left: usize, right: usize },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprNode {
    pub kind: ExprKind,
    pub span: Span,
}

/// Postorder arena. Child indices always precede the parent. The root is last.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Initializer {
    pub nodes: Vec<ExprNode>,
}
impl Initializer {
    fn push(&mut self, span: Span, kind: ExprKind) -> usize {
        let id = self.nodes.len();
        self.nodes.push(ExprNode { span, kind });
        id
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    To,
    Downto,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub left: i64,
    pub direction: Direction,
    pub right: i64,
}
impl Bounds {
    pub fn is_null(self) -> bool {
        match self.direction {
            Direction::To => self.left > self.right,
            Direction::Downto => self.left < self.right,
        }
    }
    pub fn contains(self, n: i64) -> bool {
        match self.direction {
            Direction::To => (self.left..=self.right).contains(&n),
            Direction::Downto => (self.right..=self.left).contains(&n),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    pub name: Name,
    pub kind: DeclKind,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclKind {
    Integer(Bounds),
    Subtype {
        parent: Name,
        constraint: Option<Bounds>,
    },
    Array {
        index: Bounds,
        element: Name,
    },
    Function {
        parameter: Option<Name>,
        result: Name,
    },
    Constant {
        mark: Name,
        initializer: Initializer,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitKind {
    Entity,
    Architecture,
    Package,
    PackageBody,
    PackageInstance,
    Configuration,
    Context,
}

impl UnitKind {
    /// Kinds that take part in design unit binding. The others are indexed only.
    pub fn is_bound(self) -> bool {
        matches!(
            self,
            UnitKind::Entity | UnitKind::Architecture | UnitKind::Package | UnitKind::PackageBody
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub kind: UnitKind,
    pub name: String,
    pub name_span: Span,
    /// Opening keyword through final semicolon, excluding context.
    pub span: Span,
    /// Optional library prefix on `entity`.
    pub entity_library: Option<Name>,
    /// The entity of an architecture or configuration, or the uninstantiated
    /// package of a package instantiation.
    pub entity: Option<Name>,
    pub libraries: Vec<Name>,
    pub uses: Vec<UseClause>,
    /// Declarations within the checked subset, for entities and packages.
    pub declarations: Vec<Declaration>,
}

#[derive(Debug)]
pub struct Parsed<'a> {
    pub text: &'a str,
    /// All original tokens, even when no unit could be recognized.
    pub tokens: Vec<Token>,
    /// Zero-width markers for expected tokens, in source order.
    pub missing: Vec<Token>,
    /// Lexical and syntax diagnostics, ordered by position.
    pub diagnostics: Vec<Diagnostic>,
    /// The lossless concrete syntax tree.
    pub tree: SyntaxNode,
    /// Terminated units with a well-formed name, in source order.
    pub units: Vec<Unit>,
    pub entities: Vec<Entity<'a>>,
    /// Valid constructs outside the declaration subset that `check` understands.
    pub unsupported: Vec<Diagnostic>,
    pub(crate) names: HashMap<String, Vec<usize>>,
}

impl<'a> Parsed<'a> {
    /// Return all matches. Project-level analysis decides duplicate legality.
    pub fn lookup(&self, name: &str) -> impl Iterator<Item = &Entity<'a>> {
        self.names
            .get(&name.to_ascii_lowercase())
            .into_iter()
            .flatten()
            .map(|&i| &self.entities[i])
    }
}

/// Lex and parse one source into its tree, tokens and lexical and syntax
/// diagnostics ordered by position, without deriving the unit index.
pub(crate) fn parse_tree(source: Source<'_>) -> (SyntaxNode, Vec<Token>, Vec<Diagnostic>) {
    let lexed = lex(source);
    let mut parser = core::Parser::new(source.text, source.id, &lexed.tokens, &lexed.diagnostics);
    grammar::source_file(&mut parser);
    let (green, syntax) = parser.finish();
    let tree = SyntaxNode::new_root(green);
    let mut diagnostics = lexed.diagnostics;
    diagnostics.extend(syntax);
    diagnostics.sort_by_key(|d| d.span.range.start);
    (tree, lexed.tokens, diagnostics)
}

/// Lex and parse one source. Never fails: malformed input yields error nodes
/// and diagnostics, and the tree always reprints the input exactly.
pub fn parse(source: Source<'_>) -> Parsed<'_> {
    let (tree, tokens, diagnostics) = parse_tree(source);
    let missing = tree
        .tokens()
        .filter(|t| t.is_missing())
        .map(|t| Token {
            kind: t.kind(),
            span: span(source.id, &t),
        })
        .collect();
    let mut parsed = Parsed {
        text: source.text,
        tokens,
        missing,
        diagnostics,
        tree,
        units: Vec::new(),
        entities: Vec::new(),
        unsupported: Vec::new(),
        names: HashMap::new(),
    };
    index(source, &mut parsed);
    parsed
}

fn span(source: SourceId, token: &SyntaxToken) -> Span {
    Span {
        source,
        range: token.text_range(),
    }
}

fn name(source: SourceId, token: &SyntaxToken) -> Name {
    Name {
        text: token.text().to_owned(),
        span: span(source, token),
    }
}

/// Identifier token of a simple name node.
fn simple(node: &SyntaxNode) -> Option<SyntaxToken> {
    ast::SimpleName::cast(node.clone())?.token()
}

/// `[library.]name` from a simple or once-selected name.
fn target(source: SourceId, node: &SyntaxNode) -> Option<(Option<Name>, Name)> {
    if let Some(t) = simple(node) {
        return Some((None, name(source, &t)));
    }
    let selected = ast::SelectedName::cast(node.clone())?;
    let prefix = simple(&selected.prefix()?)?;
    let suffix = selected.suffix().filter(is_identifier)?;
    Some((Some(name(source, &prefix)), name(source, &suffix)))
}

fn is_identifier(token: &SyntaxToken) -> bool {
    matches!(
        token.kind(),
        crate::Kind::Identifier | crate::Kind::ExtendedIdentifier
    )
}

/// `library.package.member` or `library.package.all`.
fn use_clause(source: SourceId, node: &SyntaxNode, clause: &SyntaxNode) -> Option<UseClause> {
    let outer = ast::SelectedName::cast(node.clone())?;
    let inner = ast::SelectedName::cast(outer.prefix()?)?;
    let library = simple(&inner.prefix()?)?;
    let package = inner.suffix().filter(is_identifier)?;
    let suffix = outer.suffix()?;
    let member = match suffix.kind() {
        crate::Kind::All => None,
        crate::Kind::Identifier => Some(name(source, &suffix)),
        _ => return None,
    };
    Some(UseClause {
        library: name(source, &library),
        package: name(source, &package),
        member,
        span: Span {
            source,
            range: clause.text_range(),
        },
    })
}

fn index<'a>(source: Source<'a>, parsed: &mut Parsed<'a>) {
    let id = source.id;
    let Some(file) = ast::SourceFile::cast(parsed.tree.clone()) else {
        return;
    };
    let errors: Vec<_> = parsed
        .diagnostics
        .iter()
        .map(|d| d.span.range.clone())
        .collect();
    // Tokens with a lexical diagnostic cannot name a unit.
    let lexical: Vec<_> = parsed
        .diagnostics
        .iter()
        .filter(|d| d.code < "DT0100")
        .map(|d| d.span.range.clone())
        .collect();
    for design in file.design_units() {
        let Some(unit) = design.library_unit() else {
            continue;
        };
        let kind = match &unit {
            LibraryUnit::Entity(_) => UnitKind::Entity,
            LibraryUnit::Architecture(_) => UnitKind::Architecture,
            LibraryUnit::Package(_) => UnitKind::Package,
            LibraryUnit::PackageBody(_) => UnitKind::PackageBody,
            LibraryUnit::PackageInstantiation(_) => UnitKind::PackageInstance,
            LibraryUnit::Configuration(_) => UnitKind::Configuration,
            LibraryUnit::Context(_) => UnitKind::Context,
            LibraryUnit::VerificationUnit(_) => continue,
        };
        let Some(token) = unit.name() else { continue };
        let range = token.text_range();
        if !unit.is_terminated()
            || lexical
                .iter()
                .any(|r| r.start < range.end && range.start < r.end)
        {
            continue;
        }
        let (entity_library, entity) = match unit.target().and_then(|t| target(id, &t)) {
            Some((library, entity)) => (library, Some(entity)),
            None if kind == UnitKind::Architecture => continue,
            None => (None, None),
        };
        let mut libraries = Vec::new();
        let mut uses = Vec::new();
        let mut outside = Vec::new();
        for item in design.context_items() {
            if let Some(clause) = ast::LibraryClause::cast(item.clone()) {
                libraries.extend(
                    clause
                        .names()
                        .filter_map(|n| n.token())
                        .map(|t| name(id, &t)),
                );
            } else if let Some(clause) = ast::UseClause::cast(item.clone()) {
                for n in clause.names() {
                    match use_clause(id, &n, &item) {
                        Some(u) => uses.push(u),
                        None => subset::unsupported(
                            &mut outside,
                            id,
                            &n,
                            "use clause outside the checked subset",
                        ),
                    }
                }
            } else {
                subset::unsupported(
                    &mut outside,
                    id,
                    &item,
                    "context reference outside the checked subset",
                );
            }
        }
        let declarations = subset::lower(id, &unit, &errors, &mut outside);
        parsed.unsupported.extend(subset::summarize(outside));
        let unit_range = unit.syntax().text_range();
        let name_text = token.text().to_owned();
        if kind == UnitKind::Entity {
            parsed
                .names
                .entry(name_text.to_ascii_lowercase())
                .or_default()
                .push(parsed.entities.len());
            parsed.entities.push(Entity {
                name: &source.text[range.clone()],
                span: Span {
                    source: id,
                    range: unit_range.clone(),
                },
            });
        }
        parsed.units.push(Unit {
            kind,
            name: name_text,
            name_span: Span { source: id, range },
            span: Span {
                source: id,
                range: unit_range,
            },
            entity_library,
            entity,
            libraries,
            uses,
            declarations,
        });
    }
    parsed.unsupported.sort_by_key(|d| d.span.range.start);
}

mod subset;
