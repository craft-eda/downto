//! Declarative parts, object, alias, attribute, component, group and
//! specification declarations, and subprograms (LRM 4, 6, 7).
use super::concurrent::skip_psl;
use super::expressions::expression;
use super::interfaces::{generic_clause, generic_map_aspect, parameter_list, port_clause};
use super::names::{name, signature, type_mark};
use super::statements::sequence_of_statements;
use super::types::{subtype_indication, type_declaration};
use super::units::{package, use_clause};
use super::{
    at_foreign_end, at_hard_boundary, code, defining_name, designator, end_clause, identifier_list,
    is_identifier,
};
use crate::Kind;
use crate::parser::core::Parser;
use crate::syntax::SyntaxKind;

/// Declarative regions with distinct sets of permitted items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Region {
    Entity,
    /// Architecture bodies and block statements.
    Block,
    Package,
    PackageBody,
    /// Subprogram bodies and processes.
    Subprogram,
    ProtectedDeclaration,
    ProtectedBody,
    /// A package declared, directly or indirectly, inside a subprogram body,
    /// process or protected type body (LRM 6.4.2.4).
    LocalPackage,
    LocalPackageBody,
    /// The declarative part of a configuration declaration.
    Configuration,
}

impl Region {
    /// Packages declared in this region hold ordinary variables.
    pub(super) fn is_local(self) -> bool {
        matches!(
            self,
            Region::Subprogram
                | Region::ProtectedBody
                | Region::LocalPackage
                | Region::LocalPackageBody
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    SubprogramDeclaration,
    SubprogramBody,
    SubprogramInstantiation,
    PackageDeclaration,
    PackageBody,
    PackageInstantiation,
    Type,
    Subtype,
    Constant,
    Signal,
    SharedVariable,
    Variable,
    File,
    Alias,
    Component,
    AttributeDeclaration,
    AttributeSpecification,
    ConfigurationSpecification,
    Disconnection,
    Use,
    GroupTemplate,
    Group,
    Psl,
}

fn allowed(region: Region, item: Item) -> bool {
    use Item::*;
    let common = matches!(
        item,
        SubprogramDeclaration
            | SubprogramInstantiation
            | PackageDeclaration
            | PackageInstantiation
            | Type
            | Subtype
            | Constant
            | File
            | Alias
            | AttributeDeclaration
            | AttributeSpecification
            | Use
            | GroupTemplate
            | Group
    );
    match region {
        Region::Entity => {
            common
                || matches!(
                    item,
                    SubprogramBody | PackageBody | Signal | SharedVariable | Disconnection | Psl
                )
        }
        Region::Block => {
            common
                || matches!(
                    item,
                    SubprogramBody
                        | PackageBody
                        | Signal
                        | SharedVariable
                        | Disconnection
                        | Psl
                        | Component
                        | ConfigurationSpecification
                )
        }
        Region::Package => {
            common
                || matches!(
                    item,
                    Signal | SharedVariable | Disconnection | Psl | Component
                )
        }
        Region::PackageBody => {
            common || matches!(item, SubprogramBody | PackageBody | SharedVariable)
        }
        Region::LocalPackage => {
            common || matches!(item, Signal | Variable | Disconnection | Psl | Component)
        }
        Region::LocalPackageBody => {
            common || matches!(item, SubprogramBody | PackageBody | Variable)
        }
        Region::Subprogram | Region::ProtectedBody => {
            common || matches!(item, SubprogramBody | PackageBody | Variable)
        }
        Region::Configuration => matches!(item, Use | AttributeSpecification | Group),
        Region::ProtectedDeclaration => {
            matches!(
                item,
                SubprogramDeclaration | SubprogramInstantiation | AttributeSpecification | Use
            )
        }
    }
}

/// Declarations up to `begin`, `end` or a unit boundary.
pub(super) fn declarative_part(p: &mut Parser<'_>, region: Region) {
    let m = p.start();
    loop {
        if p.at_end() || p.at_any(&[Kind::Begin, Kind::End]) || at_hard_boundary(p) {
            break;
        }
        // A configuration's block configuration and verification unit bindings.
        if region == Region::Configuration
            && (p.at(Kind::For) || (p.at(Kind::Use) && p.nth_at(1, Kind::Vunit)))
        {
            break;
        }
        if region == Region::ProtectedDeclaration && !at_protected_item(p) && !protected_closed(p) {
            break;
        }
        let keyword = p.current_range();
        if let Some(item) = declaration(p, region) {
            // PSL declarations are already reported as unsupported.
            if item != Item::Psl && !allowed(region, item) {
                p.report_always(
                    code::REGION,
                    "declaration is not allowed in this declarative region",
                    keyword,
                );
            }
            continue;
        }
        p.error_token(code::SYNTAX, "expected a declaration");
        let e = p.start();
        loop {
            let semicolon = p.at(Kind::Semicolon);
            p.bump();
            if semicolon
                || p.at_end()
                || p.at_any(&[Kind::Begin, Kind::End])
                || starts_declaration(p)
                || at_hard_boundary(p)
            {
                break;
            }
        }
        e.complete(p, SyntaxKind::Error);
    }
    m.complete(p, SyntaxKind::DeclarativePart);
}

/// Subprogram declarations and instantiations, attribute specifications and
/// use clauses may appear in a protected type declaration.
fn at_protected_item(p: &Parser<'_>) -> bool {
    p.at_any(&[
        Kind::Function,
        Kind::Procedure,
        Kind::Pure,
        Kind::Impure,
        Kind::Attribute,
        Kind::Use,
    ])
}

/// A protected type declaration holds no nested `end`, so the first `end`
/// ahead tells whether it is closed by `end protected`.
fn protected_closed(p: &Parser<'_>) -> bool {
    let mut n = 0;
    while let Some(k) = p.nth(n) {
        if k == Kind::End {
            return p.nth_at(n + 1, Kind::Protected);
        }
        n += 1;
    }
    false
}

pub(super) fn starts_declaration(p: &Parser<'_>) -> bool {
    use Kind::*;
    match p.current() {
        Some(
            Type | Subtype | Constant | Signal | Variable | Shared | File | Alias | Attribute
            | Component | Use | Group | Disconnect | For | Function | Procedure | Pure | Impure
            | Package | Property | Sequence,
        ) => true,
        Some(Default) => p.nth_text(1).eq_ignore_ascii_case("clock"),
        _ => false,
    }
}

/// Parse one declaration, or return None without consuming anything.
fn declaration(p: &mut Parser<'_>, region: Region) -> Option<Item> {
    use Kind::*;
    if !starts_declaration(p) {
        return None;
    }
    p.synchronized();
    Some(match p.current()? {
        Type => {
            type_declaration(p);
            Item::Type
        }
        Subtype => {
            let m = p.start();
            p.bump();
            defining_name(p, &[Is]);
            p.expect(Is, "expected 'is'");
            subtype_indication(p);
            p.expect(Semicolon, "expected ';'");
            m.complete(p, SyntaxKind::SubtypeDeclaration);
            Item::Subtype
        }
        Constant => {
            object(p, SyntaxKind::ConstantDeclaration);
            Item::Constant
        }
        Signal => {
            object(p, SyntaxKind::SignalDeclaration);
            Item::Signal
        }
        Shared if !p.nth_at(1, Variable) => {
            let range = p.nth_range(1);
            p.report(code::SYNTAX, "only variables can be shared", range);
            let (kind, item) = match p.nth(1) {
                Some(Constant) => (SyntaxKind::ConstantDeclaration, Item::Constant),
                Some(Signal) => (SyntaxKind::SignalDeclaration, Item::Signal),
                Some(File) => (SyntaxKind::FileDeclaration, Item::File),
                _ => (SyntaxKind::VariableDeclaration, Item::SharedVariable),
            };
            object(p, kind);
            item
        }
        Shared | Variable => {
            let shared = p.at(Shared);
            object(p, SyntaxKind::VariableDeclaration);
            if shared {
                Item::SharedVariable
            } else {
                Item::Variable
            }
        }
        File => {
            object(p, SyntaxKind::FileDeclaration);
            Item::File
        }
        Alias => {
            alias(p);
            Item::Alias
        }
        Attribute => attribute(p),
        Component => {
            component(p);
            Item::Component
        }
        Use => {
            use_clause(p);
            Item::Use
        }
        Group => group(p),
        Disconnect => {
            disconnection(p);
            Item::Disconnection
        }
        For => {
            configuration_specification(p);
            Item::ConfigurationSpecification
        }
        Function | Procedure | Pure | Impure => subprogram(p),
        Package => {
            if !p.enter() {
                return Some(Item::PackageDeclaration);
            }
            let kind = package(p, region.is_local());
            p.leave();
            match kind {
                SyntaxKind::PackageBody => Item::PackageBody,
                SyntaxKind::PackageInstantiation => Item::PackageInstantiation,
                _ => Item::PackageDeclaration,
            }
        }
        _ => {
            psl_declaration(p);
            Item::Psl
        }
    })
}

/// Constant, signal, variable and file declarations.
fn object(p: &mut Parser<'_>, kind: SyntaxKind) {
    let m = p.start();
    p.eat(Kind::Shared);
    p.bump();
    identifier_list(p);
    p.expect(Kind::Colon, "expected ':'");
    subtype_indication(p);
    if kind == SyntaxKind::SignalDeclaration && p.at_any(&[Kind::Register, Kind::Bus]) {
        p.bump();
    }
    if kind == SyntaxKind::FileDeclaration {
        if p.at_any(&[Kind::Open, Kind::Is]) {
            let f = p.start();
            if p.eat(Kind::Open) {
                expression(p);
            }
            p.expect(Kind::Is, "expected 'is'");
            expression(p);
            f.complete(p, SyntaxKind::FileOpenInformation);
        }
    } else if p.eat(Kind::Assign) {
        expression(p);
    }
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, kind);
}

/// `alias designator [: subtype_indication] is name [signature] ;`
fn alias(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    if p.at(Kind::CharacterLiteral) {
        let d = p.start();
        p.bump();
        d.complete(p, SyntaxKind::DefiningName);
    } else {
        designator(p, &[Kind::Is, Kind::Colon]);
    }
    if p.eat(Kind::Colon) {
        subtype_indication(p);
    }
    p.expect(Kind::Is, "expected 'is'");
    // An enumeration literal may be aliased by its character literal.
    if p.at(Kind::CharacterLiteral) {
        let n = p.start();
        p.bump();
        n.complete(p, SyntaxKind::SimpleName);
    } else {
        name(p);
    }
    if p.at(Kind::LeftBracket) {
        signature(p);
    }
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::AliasDeclaration);
}

const ENTITY_CLASSES: &[Kind] = &[
    Kind::Entity,
    Kind::Architecture,
    Kind::Configuration,
    Kind::Procedure,
    Kind::Function,
    Kind::Package,
    Kind::Type,
    Kind::Subtype,
    Kind::Constant,
    Kind::Signal,
    Kind::Variable,
    Kind::Component,
    Kind::Label,
    Kind::Literal,
    Kind::Units,
    Kind::Group,
    Kind::File,
    Kind::Property,
    Kind::Sequence,
];

fn entity_class(p: &mut Parser<'_>) {
    if p.at_any(ENTITY_CLASSES) {
        p.bump();
    } else {
        p.missing("expected an entity class");
    }
}

/// Attribute declaration `attribute x : t;` or specification `attribute x of ... is e;`.
fn attribute(p: &mut Parser<'_>) -> Item {
    let m = p.start();
    p.bump();
    let declaration = p.nth_at(1, Kind::Colon);
    if declaration {
        defining_name(p, &[Kind::Colon]);
        p.expect(Kind::Colon, "expected ':'");
        type_mark_or_missing(p);
        p.expect(Kind::Semicolon, "expected ';'");
        m.complete(p, SyntaxKind::AttributeDeclaration);
        return Item::AttributeDeclaration;
    }
    // The designator refers to an attribute declared elsewhere.
    simple_name(p);
    p.expect(Kind::Of, "expected 'of' or ':'");
    let spec = p.start();
    let list = p.start();
    if p.at_any(&[Kind::Others, Kind::All]) {
        p.bump();
    } else {
        loop {
            let d = p.start();
            if p.at_any(&[
                Kind::Identifier,
                Kind::ExtendedIdentifier,
                Kind::CharacterLiteral,
                Kind::StringLiteral,
            ]) {
                p.bump();
            } else {
                p.missing("expected an entity designator");
            }
            if p.at(Kind::LeftBracket) {
                signature(p);
            }
            d.complete(p, SyntaxKind::EntityDesignator);
            if !p.eat(Kind::Comma) {
                break;
            }
        }
    }
    list.complete(p, SyntaxKind::EntityNameList);
    p.expect(Kind::Colon, "expected ':'");
    entity_class(p);
    spec.complete(p, SyntaxKind::EntitySpecification);
    p.expect(Kind::Is, "expected 'is'");
    expression(p);
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::AttributeSpecification);
    Item::AttributeSpecification
}

fn simple_name(p: &mut Parser<'_>) {
    if is_identifier(p.current()) {
        let n = p.start();
        p.bump();
        n.complete(p, SyntaxKind::SimpleName);
    } else {
        p.missing("expected an identifier");
    }
}

fn type_mark_or_missing(p: &mut Parser<'_>) {
    if type_mark(p).is_none() {
        p.missing("expected a type mark");
    }
}

/// `component id [is] [generic_clause] [port_clause] end component [id] ;`
fn component(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let name = defining_name(p, &[Kind::Is, Kind::Generic, Kind::Port, Kind::End]);
    p.eat(Kind::Is);
    if p.at(Kind::Generic) {
        generic_clause(p);
    }
    if p.at(Kind::Port) {
        port_clause(p);
    }
    end_clause(
        p,
        &[Kind::Component],
        true,
        name,
        "expected 'end component'",
    );
    m.complete(p, SyntaxKind::ComponentDeclaration);
}

/// Group template `group t is (signal, label <>);` or group `group g : t (a, b);`.
fn group(p: &mut Parser<'_>) -> Item {
    let m = p.start();
    p.bump();
    defining_name(p, &[Kind::Is, Kind::Colon]);
    if p.eat(Kind::Is) {
        p.expect(Kind::LeftParen, "expected '('");
        loop {
            let e = p.start();
            entity_class(p);
            p.eat(Kind::Box);
            e.complete(p, SyntaxKind::EntityClassEntry);
            if !p.eat(Kind::Comma) {
                break;
            }
        }
        p.expect(Kind::RightParen, "expected ')'");
        p.expect(Kind::Semicolon, "expected ';'");
        m.complete(p, SyntaxKind::GroupTemplateDeclaration);
        return Item::GroupTemplate;
    }
    p.expect(Kind::Colon, "expected ':' or 'is'");
    type_mark_or_missing(p);
    let list = p.start();
    p.expect(Kind::LeftParen, "expected '('");
    loop {
        if p.at(Kind::CharacterLiteral) {
            let l = p.start();
            p.bump();
            l.complete(p, SyntaxKind::Literal);
        } else {
            name(p);
        }
        if !p.eat(Kind::Comma) {
            break;
        }
    }
    p.expect(Kind::RightParen, "expected ')'");
    list.complete(p, SyntaxKind::GroupConstituentList);
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::GroupDeclaration);
    Item::Group
}

/// `names | others | all` followed by `:` and a type or component mark.
pub(super) fn labelled_list(p: &mut Parser<'_>, kind: SyntaxKind) {
    let list = p.start();
    if p.at_any(&[Kind::Others, Kind::All]) {
        p.bump();
    } else {
        loop {
            if kind == SyntaxKind::InstantiationList {
                simple_name(p);
            } else {
                name(p);
            }
            if !p.eat(Kind::Comma) {
                break;
            }
        }
    }
    list.complete(p, kind);
    p.expect(Kind::Colon, "expected ':'");
    type_mark_or_missing(p);
}

/// `disconnect signal_list : type_mark after time_expression ;`
fn disconnection(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    labelled_list(p, SyntaxKind::SignalList);
    p.expect(Kind::After, "expected 'after'");
    expression(p);
    p.expect(Kind::Semicolon, "expected ';'");
    m.complete(p, SyntaxKind::DisconnectionSpecification);
}

/// `for instantiation_list : component binding_indication ; [end for ;]`
fn configuration_specification(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump();
    let spec = p.start();
    labelled_list(p, SyntaxKind::InstantiationList);
    spec.complete(p, SyntaxKind::ComponentSpecification);
    binding_indication(p);
    p.expect(Kind::Semicolon, "expected ';'");
    if p.at(Kind::Use) && p.nth_at(1, Kind::Vunit) {
        vunit_binding(p);
    }
    if p.at(Kind::End) && p.nth_at(1, Kind::For) {
        p.bump();
        p.bump();
        p.expect(Kind::Semicolon, "expected ';'");
    }
    m.complete(p, SyntaxKind::ConfigurationSpecification);
}

/// `use vunit name {, name} ;` is reported as unsupported and kept as an error node.
pub(super) fn vunit_binding(p: &mut Parser<'_>) {
    p.error_token(
        code::UNSUPPORTED,
        "verification unit binding is not supported yet",
    );
    let e = p.start();
    p.skip_balanced(&[]);
    e.complete(p, SyntaxKind::Error);
}

/// `[use entity_aspect] [generic_map_aspect] [port_map_aspect]`
pub(super) fn binding_indication(p: &mut Parser<'_>) {
    let m = p.start();
    if p.eat(Kind::Use) {
        let a = p.start();
        match p.current() {
            Some(Kind::Entity) => {
                p.bump();
                type_mark_or_missing(p);
                if p.eat(Kind::LeftParen) {
                    simple_name(p);
                    p.expect(Kind::RightParen, "expected ')'");
                }
            }
            Some(Kind::Configuration) => {
                p.bump();
                type_mark_or_missing(p);
            }
            Some(Kind::Open) => p.bump(),
            _ => p.missing("expected 'entity', 'configuration' or 'open'"),
        }
        a.complete(p, SyntaxKind::EntityAspect);
    }
    if p.at(Kind::Generic) {
        generic_map_aspect(p, false);
    }
    if p.at(Kind::Port) {
        super::interfaces::port_map_aspect(p);
    }
    m.complete(p, SyntaxKind::BindingIndication);
}

/// PSL declarations in declarative parts are kept as tokens and reported.
fn psl_declaration(p: &mut Parser<'_>) {
    p.error_token(code::UNSUPPORTED, "PSL declarations are not supported yet");
    let m = p.start();
    skip_psl(p);
    m.complete(p, SyntaxKind::PslDeclaration);
}

/// Subprogram declaration, body or instantiation.
fn subprogram(p: &mut Parser<'_>) -> Item {
    let m = p.start();
    // `function f is new g ...;`
    let purity = usize::from(p.at_any(&[Kind::Pure, Kind::Impure]));
    if p.nth_at(purity + 2, Kind::Is) && p.nth_at(purity + 3, Kind::New) {
        if purity == 1 {
            let range = p.current_range();
            p.report(
                code::SYNTAX,
                "a subprogram instantiation has no purity",
                range,
            );
        }
        p.eat(Kind::Pure);
        p.eat(Kind::Impure);
        p.bump();
        designator(p, &[Kind::Is]);
        p.bump();
        p.bump();
        if is_identifier(p.current()) {
            name(p);
        } else {
            p.missing("expected a name");
        }
        if p.at(Kind::LeftBracket) {
            signature(p);
        }
        if p.at(Kind::Generic) {
            generic_map_aspect(p, false);
        }
        p.expect(Kind::Semicolon, "expected ';'");
        m.complete(p, SyntaxKind::SubprogramInstantiation);
        return Item::SubprogramInstantiation;
    }
    let (function, name) = subprogram_specification(p);
    if p.eat(Kind::Semicolon) {
        m.complete(p, SyntaxKind::SubprogramDeclaration);
        return Item::SubprogramDeclaration;
    }
    if !p.at(Kind::Is) {
        p.expect(Kind::Semicolon, "expected ';' or 'is'");
        m.complete(p, SyntaxKind::SubprogramDeclaration);
        return Item::SubprogramDeclaration;
    }
    p.bump();
    if !p.enter() {
        m.complete(p, SyntaxKind::SubprogramBody);
        return Item::SubprogramBody;
    }
    declarative_part(p, Region::Subprogram);
    p.leave();
    if p.expect(Kind::Begin, "expected 'begin'") || !p.at(Kind::End) {
        sequence_of_statements(p, &[]);
    }
    // `end package`, `end architecture` and the like close an enclosing
    // construct: this body is unclosed and leaves them alone.
    let own = [Kind::Function, Kind::Procedure];
    if at_foreign_end(p, &own) {
        p.error(code::SYNTAX, "expected 'end' to close the subprogram");
        p.missing_token(Kind::End);
        p.missing_token(Kind::Semicolon);
    } else {
        let keyword = if function {
            Kind::Function
        } else {
            Kind::Procedure
        };
        end_clause(p, &[keyword], false, name, "expected 'end'");
    }
    m.complete(p, SyntaxKind::SubprogramBody);
    Item::SubprogramBody
}

/// `[pure|impure] function designator [header] [[parameter] (list)] return type_mark`
/// or `procedure designator [header] [[parameter] (list)]`. Returns whether it
/// is a function and the designator spelling.
pub(super) fn subprogram_specification<'t>(p: &mut Parser<'t>) -> (bool, Option<&'t str>) {
    let m = p.start();
    let pure = p.at_any(&[Kind::Pure, Kind::Impure]);
    if pure {
        p.bump();
    }
    let function = if p.at(Kind::Function) {
        p.bump();
        true
    } else {
        p.expect(Kind::Procedure, "expected 'function' or 'procedure'");
        if pure {
            p.report(
                code::SYNTAX,
                "only functions can be pure or impure",
                p.current_range(),
            );
        }
        false
    };
    let follow = [
        Kind::Is,
        Kind::Semicolon,
        Kind::LeftParen,
        Kind::Return,
        Kind::Generic,
        Kind::Parameter,
    ];
    let name = designator(p, &follow);
    if p.at(Kind::Generic) {
        let h = p.start();
        generic_clause_inline(p);
        if p.at(Kind::Generic) && p.nth_at(1, Kind::Map) {
            generic_map_aspect(p, false);
        }
        h.complete(p, SyntaxKind::SubprogramHeader);
    }
    if p.at_any(&[Kind::Parameter, Kind::LeftParen]) {
        parameter_list(p);
    }
    if function {
        p.expect(Kind::Return, "expected 'return'");
        type_mark_or_missing(p);
    } else if p.at(Kind::Return) {
        p.error_token(code::SYNTAX, "a procedure has no return type");
        let e = p.start();
        p.bump();
        type_mark(p);
        e.complete(p, SyntaxKind::Error);
    }
    m.complete(p, SyntaxKind::SubprogramSpecification);
    (function, name)
}

/// A subprogram header's generic clause has no trailing semicolon.
fn generic_clause_inline(p: &mut Parser<'_>) {
    super::interfaces::generic_clause_without_semicolon(p);
}
