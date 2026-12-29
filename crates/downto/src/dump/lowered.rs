//! The `hir` dump: regions and declarations of each unit with their
//! expressions as s-expressions, and optionally the bodies.
//!
//! Positions appear only as ordinals within a region. Expressions print
//! iteratively, so chains of any length print without deep recursion.
use crate::hir::{
    Actual, Assoc, Binding, Body, Choice, Constraint, Decl, DeclData, DeclExprs, DeclKind, Delay,
    Direction, ElementAssoc, Entities, EntityAspect, EntryKind, Expr, ExprId, ExternalClass,
    GenerateKind, Index, Instances, InstantiatedUnit, ItemTree, LabelClass, ListKind, Literal,
    Mark, Mode, ObjectClass, Owner, PackageActuals, PathKind, Purity, RegionData, RegionId,
    Resolution, Scheme, Seg, Sensitivity, SignalKind, Signals, Signature, StmtId, StmtKind,
    SubprogramDefault, SubprogramForm, TypeDef, TypeKind, Values, Waveform, Waveforms,
};
use crate::hir::{BodyKind, HirBody, HirReport, HirUnit};
use crate::index::FileAstId;
use std::fmt::Write as _;

/// Print `report`. `filter` keeps units of one library and primary name;
/// `bodies` adds the bodies of each unit.
///
/// ```text
/// work.p package p.vhd
///   0 library ieee
///   1 use ieee.std_logic_1164.all
///   2 constant width : (subtype natural) := 8
///   3 type word array ((downto 7 0)) of (subtype std_ulogic)
///   4 implicit word
/// ```
pub fn hir(report: &HirReport, filter: Option<(&str, &str)>, bodies: bool) -> String {
    hir_with_digest(report, filter, bodies, false)
}

/// [`hir`], with `digest` adding a line `digest <hex>` after each unit
/// header: a hash of the unit's item tree, declaration expressions and
/// bodies. Units with equal lowered forms have equal digests wherever their
/// text sits in its file.
pub fn hir_with_digest(
    report: &HirReport,
    filter: Option<(&str, &str)>,
    bodies: bool,
    digest: bool,
) -> String {
    let mut out = String::new();
    for unit in &report.units {
        if let Some((library, name)) = filter
            && (unit.id.library != crate::base::Name::new(library)
                || unit.id.primary != crate::base::Name::new(name))
        {
            continue;
        }
        print_unit(&mut out, unit, bodies, digest);
    }
    out
}

fn print_unit(out: &mut String, unit: &HirUnit, bodies: bool, with_digest: bool) {
    let id = &unit.id;
    let _ = write!(out, "{}.{}", id.library, id.primary);
    if let Some(arch) = &id.secondary {
        let _ = write!(out, "({arch})");
    }
    let _ = write!(out, " {} {}", id.kind.word(), unit.path);
    if unit.tree.has_generic_map(ItemTree::ROOT) {
        out.push_str(" [mapped]");
    }
    out.push('\n');
    if with_digest {
        let _ = writeln!(out, "  digest {:016x}", digest(unit));
    }
    let p = Printer {
        tree: &unit.tree,
        exprs: &unit.exprs.exprs,
        data: &unit.exprs.decls,
        region_data: &unit.exprs.regions,
        items: None,
    };
    if let Some(data) = unit.exprs.regions.first() {
        match data {
            RegionData::Instance {
                uninstantiated,
                generic_map,
            } => {
                let _ = write!(out, "  new {}", p.expr(*uninstantiated));
                p.map(out, " generic map", generic_map.as_deref());
                out.push('\n');
            }
            RegionData::GenericMap(map) => {
                out.push_str("  generic map");
                p.map(out, "", Some(map));
                out.push('\n');
            }
            _ => {}
        }
    }
    if !unit.tree.regions.is_empty() {
        p.region(out, ItemTree::ROOT, 1);
    }
    if bodies {
        for b in &unit.bodies {
            print_body(out, unit, b, 1);
        }
    }
}

fn print_body(out: &mut String, unit: &HirUnit, b: &HirBody, depth: usize) {
    indent(out, depth);
    let kind = match b.kind {
        BodyKind::Concurrent => "concurrent",
        BodyKind::Process => "process",
        BodyKind::Function => "function",
        BodyKind::Procedure => "procedure",
    };
    let _ = write!(out, "body {kind}");
    if let Some(name) = &b.name {
        let _ = write!(out, " {name}");
    }
    out.push('\n');
    let body: &Body = &b.body;
    let p = Printer {
        tree: &body.locals,
        exprs: &body.exprs,
        data: &body.decl_data,
        region_data: &[],
        items: Some((&unit.tree, &unit.exprs)),
    };
    match &body.sensitivity {
        Some(Sensitivity::All) => {
            indent(out, depth + 1);
            out.push_str("sensitivity all\n");
        }
        Some(Sensitivity::List(list)) => {
            indent(out, depth + 1);
            out.push_str("sensitivity");
            for &e in list {
                let _ = write!(out, " {}", p.expr(e));
            }
            out.push('\n');
        }
        None => {}
    }
    if !body.locals.regions.is_empty() && b.kind != BodyKind::Concurrent {
        p.entries(out, ItemTree::ROOT, depth + 1);
    }
    for &s in &body.top {
        p.stmt(out, body, s, depth + 1);
    }
    for n in &b.nested {
        print_body(out, unit, n, depth + 1);
    }
}

fn indent(out: &mut String, depth: usize) {
    for _ in 0..depth.min(64) {
        out.push_str("  ");
    }
}

struct Printer<'a> {
    tree: &'a ItemTree,
    exprs: &'a [Expr],
    data: &'a [DeclData],
    region_data: &'a [RegionData],
    /// The unit's item tree and declaration expressions, for a body.
    items: Option<(&'a ItemTree, &'a DeclExprs)>,
}

fn list_word(kind: ListKind) -> &'static str {
    match kind {
        ListKind::Generic => "generics",
        ListKind::Port => "ports",
        ListKind::Parameter => "parameters",
    }
}

fn opt_name(name: &Option<crate::base::Name>) -> String {
    name.as_ref()
        .map_or_else(|| "<missing>".to_owned(), |n| n.to_string())
}

/// A type mark path joined by dots, or `?` when it has none.
fn mark_text(mark: &Mark) -> String {
    match &mark.path {
        Some(segs) => segs
            .iter()
            .map(|s| match s {
                Seg::Name(n) => n.to_string(),
                Seg::All => "all".to_owned(),
            })
            .collect::<Vec<_>>()
            .join("."),
        None => "?".to_owned(),
    }
}

/// The word for a label class in label declarations.
fn label_word(class: LabelClass) -> &'static str {
    match class {
        LabelClass::Process => "process",
        LabelClass::Block => "block",
        LabelClass::Generate => "generate",
        LabelClass::Loop => "loop",
        LabelClass::Statement => "statement",
    }
}

/// 64-bit FNV-1a of the offset-free parts of a unit: its item tree,
/// declaration expressions and bodies, without source maps.
fn digest(unit: &HirUnit) -> u64 {
    fn bodies(b: &HirBody, text: &mut String) {
        let _ = write!(text, "{:?}{:?}{:?}", b.kind, b.name, b.body);
        for n in &b.nested {
            bodies(n, text);
        }
    }
    let mut text = format!("{:?}{:?}", unit.tree, unit.exprs);
    for b in &unit.bodies {
        bodies(b, &mut text);
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

impl Printer<'_> {
    fn data(&self, decl: usize) -> &DeclData {
        self.data.get(decl).unwrap_or(&DeclData::None)
    }

    /// The label declared for statement node `ast`, if any.
    fn label(&self, ast: FileAstId) -> Option<String> {
        self.tree
            .decls_of_ast(ast)
            .map(|d| self.tree.decl(d))
            .find(|d| matches!(d.kind, DeclKind::Label(_)))
            .and_then(|d| d.name.as_ref().map(|n| n.to_string()))
    }

    fn region(&self, out: &mut String, id: RegionId, depth: usize) {
        self.entries(out, id, depth);
        // Regions of statements and configuration items, which no entry owns.
        for child in self.tree.children(id) {
            let region = self.tree.region(child);
            let header = match &region.owner {
                Owner::Process { ast } => {
                    format!("process {}", self.label(*ast).unwrap_or_default())
                }
                Owner::Block { ast } => format!("block {}", self.label(*ast).unwrap_or_default()),
                Owner::ForGenerate { ast } => {
                    format!("for-generate {}", self.label(*ast).unwrap_or_default())
                }
                Owner::Alternative { label, .. } => {
                    let mut h = match label {
                        Some(l) => format!("alternative {l}"),
                        None => "alternative".to_owned(),
                    };
                    if let Some(a) = self.tree.alternative(child) {
                        let kind = match a.kind {
                            GenerateKind::If => "if-generate",
                            GenerateKind::Case => "case-generate",
                        };
                        let _ = write!(h, " [{} of {kind} {}]", a.position + 1, opt_name(&a.label));
                    }
                    h
                }
                Owner::BlockConfiguration { name, .. } => {
                    let mut h = format!("for {}", opt_name(name));
                    if let Some(RegionData::BlockConfiguration { index: Some(i) }) =
                        self.region_data.get(child.0 as usize)
                    {
                        let _ = write!(h, " ({})", self.expr(*i));
                    }
                    h
                }
                Owner::ComponentConfiguration { instances, .. } => {
                    let mut h = format!("for {}", instances_text(instances));
                    if let Some(RegionData::ComponentConfiguration { component, binding }) =
                        self.region_data.get(child.0 as usize)
                    {
                        let _ = write!(h, " : {}", self.expr(*component));
                        if let Some(b) = binding {
                            self.binding(&mut h, b);
                        }
                    }
                    h
                }
                Owner::Loop { .. } => "loop".to_owned(),
                _ => continue,
            };
            indent(out, depth);
            out.push_str(header.trim_end());
            out.push('\n');
            self.region(out, child, depth + 1);
        }
    }

    fn entries(&self, out: &mut String, id: RegionId, depth: usize) {
        let region = self.tree.region(id);
        let mut uses = region.uses.iter().peekable();
        for entry in &region.entries {
            while let Some(u) = uses.next_if(|u| u.ordinal < entry.ordinal) {
                use_line(out, u, depth);
            }
            indent(out, depth);
            let _ = write!(out, "{} ", entry.ordinal);
            match &entry.kind {
                EntryKind::Library(name) => {
                    let _ = writeln!(out, "library {name}");
                }
                EntryKind::ImplicitOps(d) => {
                    let _ = writeln!(out, "implicit {}", opt_name(&self.tree.decl(*d).name));
                }
                EntryKind::Interface(r) => {
                    if let Owner::Interface(kind) = self.tree.region(*r).owner {
                        out.push_str(list_word(kind));
                    }
                    out.push('\n');
                    self.region(out, *r, depth + 1);
                }
                EntryKind::Decl(d) => {
                    let decl = self.tree.decl(*d);
                    self.decl(out, decl, d.0 as usize);
                    if let Some(mark) = &decl.mark {
                        let _ = write!(out, " [mark {}]", mark_text(mark));
                    }
                    if let Some(sig) = &decl.signature {
                        let params: Vec<String> = sig.params.iter().map(mark_text).collect();
                        let _ = write!(out, " [signature {}", params.join(", "));
                        if let Some(r) = &sig.result {
                            let _ = write!(out, " return {}", mark_text(r));
                        }
                        out.push(']');
                    }
                    if decl.region.is_some_and(|r| self.tree.has_generic_map(r)) {
                        out.push_str(" [mapped]");
                    }
                    let list = self.tree.list(*d);
                    if list.len > 1 {
                        let _ = write!(out, " [name {} of {}]", list.position + 1, list.len);
                    }
                    out.push('\n');
                    if let Some(r) = decl.region {
                        self.region(out, r, depth + 1);
                    }
                }
            }
        }
        for u in uses {
            use_line(out, u, depth);
        }
    }

    fn decl(&self, out: &mut String, decl: &Decl, index: usize) {
        let name = opt_name(&decl.name);
        let data = self.data(index);
        match &decl.kind {
            DeclKind::Type(kind) => {
                let _ = write!(out, "type {name}");
                match (kind, data) {
                    (_, DeclData::Type(TypeDef::Range(r))) => {
                        let _ = write!(out, " range {}", self.expr(*r));
                    }
                    (_, DeclData::Type(TypeDef::Physical(r))) => {
                        let _ = write!(out, " physical {}", self.expr(*r));
                    }
                    (_, DeclData::Type(TypeDef::Array { indices, element })) => {
                        out.push_str(" array (");
                        for (i, index) in indices.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            match index {
                                Index::Unbounded(m) => {
                                    let _ = write!(out, "{} range <>", self.expr(*m));
                                }
                                Index::Constrained(r) => out.push_str(&self.expr(*r)),
                            }
                        }
                        let _ = write!(out, ") of {}", self.expr(*element));
                    }
                    (_, DeclData::Type(TypeDef::Access(s))) => {
                        let _ = write!(out, " access {}", self.expr(*s));
                    }
                    (_, DeclData::Type(TypeDef::File(m))) => {
                        let _ = write!(out, " file of {}", self.expr(*m));
                    }
                    (TypeKind::Enumeration, _) => out.push_str(" enumeration"),
                    (TypeKind::Record, _) => out.push_str(" record"),
                    (TypeKind::Protected, _) => out.push_str(" protected"),
                    (TypeKind::ProtectedBody, _) => out.push_str(" protected body"),
                    (TypeKind::Incomplete, _) => out.push_str(" incomplete"),
                    _ => out.push_str(" <missing>"),
                }
            }
            DeclKind::Subtype => {
                let _ = write!(out, "subtype {name}");
                if let DeclData::Subtype(s) = data {
                    let _ = write!(out, " is {}", self.expr(*s));
                }
            }
            DeclKind::Constant { deferred } => {
                let _ = write!(out, "constant {name}");
                self.object(out, data);
                if *deferred {
                    out.push_str(" deferred");
                }
            }
            DeclKind::Signal(kind) => {
                let _ = write!(out, "signal {name}");
                self.object(out, data);
                match kind {
                    SignalKind::Register => out.push_str(" register"),
                    SignalKind::Bus => out.push_str(" bus"),
                    SignalKind::Plain => {}
                }
            }
            DeclKind::Variable { shared } => {
                if *shared {
                    out.push_str("shared ");
                }
                let _ = write!(out, "variable {name}");
                self.object(out, data);
            }
            DeclKind::File => {
                let _ = write!(out, "file {name}");
                if let DeclData::File {
                    subtype,
                    open_kind,
                    name,
                } = data
                {
                    let _ = write!(out, " : {}", self.expr(*subtype));
                    if let Some(k) = open_kind {
                        let _ = write!(out, " open {}", self.expr(*k));
                    }
                    if let Some(n) = name {
                        let _ = write!(out, " is {}", self.expr(*n));
                    }
                }
            }
            DeclKind::Alias { .. } => {
                let _ = write!(out, "alias {name}");
                if let DeclData::Alias {
                    subtype,
                    target,
                    signature,
                } = data
                {
                    if let Some(s) = subtype {
                        let _ = write!(out, " : {}", self.expr(*s));
                    }
                    let _ = write!(out, " is {}", self.expr(*target));
                    if let Some(s) = signature {
                        out.push(' ');
                        out.push_str(&self.signature(s));
                    }
                }
            }
            DeclKind::Attribute => {
                let _ = write!(out, "attribute {name}");
                if let DeclData::Mark(m) = data {
                    let _ = write!(out, " : {}", self.expr(*m));
                }
            }
            DeclKind::AttributeSpec { class, entities } => {
                let _ = write!(out, "attribute {name} of ");
                let signatures = match data {
                    DeclData::AttributeSpec { signatures, .. } => signatures.as_slice(),
                    _ => &[],
                };
                match entities {
                    Entities::Others => out.push_str("others"),
                    Entities::All => out.push_str("all"),
                    Entities::List(list) => {
                        for (i, (n, _)) in list.iter().enumerate() {
                            if i > 0 {
                                out.push_str(", ");
                            }
                            out.push_str(&opt_name(n));
                            if let Some(Some(s)) = signatures.get(i) {
                                out.push_str(&self.signature(s));
                            }
                        }
                    }
                }
                let class = class.map_or("<missing>".to_owned(), |c| format!("{c:?}"));
                let _ = write!(out, " : {}", class.to_ascii_lowercase());
                if let DeclData::AttributeSpec { value, .. } = data {
                    let _ = write!(out, " is {}", self.expr(*value));
                }
            }
            DeclKind::Component => {
                let _ = write!(out, "component {name}");
            }
            DeclKind::Subprogram {
                function,
                purity,
                form,
                generic,
            } => {
                match purity {
                    Some(Purity::Pure) => out.push_str("pure "),
                    Some(Purity::Impure) => out.push_str("impure "),
                    None => {}
                }
                let word = if *function { "function" } else { "procedure" };
                let _ = write!(out, "{word} {name}");
                match form {
                    SubprogramForm::Declaration => {}
                    SubprogramForm::Body => out.push_str(" body"),
                    SubprogramForm::Instance => out.push_str(" instance"),
                }
                if *generic {
                    out.push_str(" generic");
                }
                if let DeclData::Subprogram {
                    result,
                    uninstantiated,
                    signature,
                    generic_map,
                } = data
                {
                    if let Some(u) = uninstantiated {
                        let _ = write!(out, " of {}", self.expr(*u));
                    }
                    if let Some(s) = signature {
                        out.push(' ');
                        out.push_str(&self.signature(s));
                    }
                    self.map(out, " generic map", generic_map.as_deref());
                    if let Some(r) = result {
                        let _ = write!(out, " return {}", self.expr(*r));
                    }
                }
            }
            DeclKind::Package { generic } => {
                let _ = write!(out, "package {name}");
                let mapped = matches!(
                    data,
                    DeclData::Package {
                        generic_map: Some(_),
                        ..
                    }
                );
                if *generic || mapped {
                    out.push_str(" generic");
                }
                if let DeclData::Package { generic_map, .. } = data {
                    self.map(out, " generic map", generic_map.as_deref());
                }
            }
            DeclKind::PackageBody => {
                let _ = write!(out, "package body {name}");
            }
            DeclKind::PackageInstance => {
                let _ = write!(out, "package {name}");
                self.package_data(out, data);
            }
            DeclKind::InterfaceObject {
                class, mode, bus, ..
            } => {
                let class = match class {
                    ObjectClass::Constant => "constant",
                    ObjectClass::Signal => "signal",
                    ObjectClass::Variable => "variable",
                    ObjectClass::File => "file",
                };
                let mode = match mode {
                    Mode::In => "in",
                    Mode::Out => "out",
                    Mode::Inout => "inout",
                    Mode::Buffer => "buffer",
                    Mode::Linkage => "linkage",
                };
                // An interface file has no mode.
                if class == "file" {
                    let _ = write!(out, "{class} {name}");
                } else {
                    let _ = write!(out, "{class} {name} {mode}");
                }
                self.object(out, data);
                if *bus {
                    out.push_str(" bus");
                }
            }
            DeclKind::InterfaceType => {
                let _ = write!(out, "type {name}");
            }
            DeclKind::InterfaceSubprogram {
                function, default, ..
            } => {
                let word = if *function { "function" } else { "procedure" };
                let _ = write!(out, "{word} {name}");
                if let DeclData::InterfaceSubprogram { result, default: d } = data {
                    if let Some(r) = result {
                        let _ = write!(out, " return {}", self.expr(*r));
                    }
                    match (default, d) {
                        (SubprogramDefault::Box, _) => out.push_str(" is <>"),
                        (SubprogramDefault::Name, Some(d)) => {
                            let _ = write!(out, " is {}", self.expr(*d));
                        }
                        _ => {}
                    }
                }
            }
            DeclKind::InterfacePackage { actuals } => {
                let _ = write!(out, "package {name}");
                match (actuals, data) {
                    (
                        PackageActuals::Map,
                        DeclData::Package {
                            uninstantiated: Some(u),
                            generic_map,
                        },
                    ) => {
                        let _ = write!(out, " is new {}", self.expr(*u));
                        self.map(out, " generic map", generic_map.as_deref());
                    }
                    (
                        _,
                        DeclData::Package {
                            uninstantiated: Some(u),
                            ..
                        },
                    ) => {
                        let actual = if *actuals == PackageActuals::Box {
                            "<>"
                        } else {
                            "default"
                        };
                        let _ = write!(out, " is new {} generic map ({actual})", self.expr(*u));
                    }
                    _ => {}
                }
            }
            DeclKind::GroupTemplate { .. } => {
                let _ = write!(out, "group template {name}");
            }
            DeclKind::Group => {
                let _ = write!(out, "group {name}");
                if let DeclData::Group {
                    template,
                    constituents,
                } = data
                {
                    let _ = write!(out, " : {} (", self.expr(*template));
                    for (i, c) in constituents.iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        out.push_str(&self.expr(*c));
                    }
                    out.push(')');
                }
            }
            DeclKind::Disconnection => {
                out.push_str("disconnect");
                if let DeclData::Disconnection {
                    signals,
                    mark,
                    after,
                } = data
                {
                    match signals {
                        Signals::Others => out.push_str(" others"),
                        Signals::All => out.push_str(" all"),
                        Signals::List(list) => {
                            for (i, s) in list.iter().enumerate() {
                                out.push_str(if i > 0 { ", " } else { " " });
                                out.push_str(&self.expr(*s));
                            }
                        }
                    }
                    let _ = write!(out, " : {} after {}", self.expr(*mark), self.expr(*after));
                }
            }
            DeclKind::ConfigurationSpec { instances } => {
                let _ = write!(out, "for {}", instances_text(instances));
                if let DeclData::ConfigurationSpec { component, binding } = data {
                    let _ = write!(out, " : {}", self.expr(*component));
                    self.binding(out, binding);
                }
            }
            DeclKind::Label(class) => {
                let _ = write!(out, "label {name} {}", label_word(*class));
            }
            DeclKind::Guard => {
                let _ = write!(out, "signal {name} : boolean implicit");
            }
            DeclKind::EnumLiteral => {
                let _ = write!(out, "literal {name}");
            }
            DeclKind::PhysicalUnit { primary } => {
                let _ = write!(out, "unit {name}");
                if *primary {
                    out.push_str(" primary");
                }
                if let DeclData::Unit(v) = data {
                    let _ = write!(out, " = {}", self.expr(*v));
                }
            }
            DeclKind::Field => {
                let _ = write!(out, "field {name}");
                self.object(out, data);
            }
            DeclKind::GenerateParameter | DeclKind::LoopParameter => {
                let _ = write!(out, "parameter {name}");
                if let DeclData::Parameter(r) = data {
                    let _ = write!(out, " in {}", self.expr(*r));
                }
            }
        }
    }

    fn package_data(&self, out: &mut String, data: &DeclData) {
        if let DeclData::Package {
            uninstantiated,
            generic_map,
        } = data
        {
            if let Some(u) = uninstantiated {
                let _ = write!(out, " is new {}", self.expr(*u));
            }
            self.map(out, " generic map", generic_map.as_deref());
        }
    }

    fn object(&self, out: &mut String, data: &DeclData) {
        if let DeclData::Object { subtype, init } = data {
            let _ = write!(out, " : {}", self.expr(*subtype));
            if let Some(i) = init {
                let _ = write!(out, " := {}", self.expr(*i));
            }
        }
    }

    fn binding(&self, out: &mut String, b: &Binding) {
        match &b.aspect {
            Some(EntityAspect::Entity { name, architecture }) => {
                let _ = write!(out, " use entity {}", self.expr(*name));
                if let Some(a) = architecture {
                    let _ = write!(out, "({a})");
                }
            }
            Some(EntityAspect::Configuration(c)) => {
                let _ = write!(out, " use configuration {}", self.expr(*c));
            }
            Some(EntityAspect::Open) => out.push_str(" use open"),
            None => {}
        }
        self.map(out, " generic map", b.generic_map.as_deref());
        self.map(out, " port map", b.port_map.as_deref());
    }

    fn map(&self, out: &mut String, word: &str, map: Option<&[Assoc]>) {
        let Some(map) = map else { return };
        out.push_str(word);
        out.push_str(" (");
        for (i, a) in map.iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(&self.assoc_text(a));
        }
        out.push(')');
    }

    fn assoc_text(&self, a: &Assoc) -> String {
        let mut out = String::new();
        render(self.exprs, &mut out, vec![Task::Assoc(a)]);
        out
    }

    fn signature(&self, s: &Signature) -> String {
        let mut out = String::new();
        render(self.exprs, &mut out, vec![Task::Signature(s)]);
        out
    }

    fn expr(&self, id: ExprId) -> String {
        let mut out = String::new();
        render(self.exprs, &mut out, vec![Task::Expr(id)]);
        out
    }

    fn choices(&self, choices: &[Choice]) -> String {
        let mut out = String::new();
        render(self.exprs, &mut out, vec![Task::Choices(choices)]);
        out
    }

    fn waveform(&self, w: &Waveform) -> String {
        match w {
            Waveform::Unaffected => "unaffected".to_owned(),
            Waveform::Elements(elements) => {
                let mut out = String::from("[");
                for (i, (v, t)) in elements.iter().enumerate() {
                    if i > 0 {
                        out.push(' ');
                    }
                    match t {
                        Some(t) => {
                            let _ = write!(out, "(after {} {})", self.expr(*v), self.expr(*t));
                        }
                        None => out.push_str(&self.expr(*v)),
                    }
                }
                out.push(']');
                out
            }
        }
    }

    fn stmt(&self, out: &mut String, body: &Body, id: StmtId, depth: usize) {
        let stmt = body.stmt(id);
        indent(out, depth);
        if let Some(l) = &stmt.label {
            let _ = write!(out, "{l}: ");
        }
        if stmt.postponed {
            out.push_str("postponed ");
        }
        let block = |out: &mut String, stmts: &[StmtId], depth: usize| {
            for &s in stmts {
                self.stmt(out, body, s, depth);
            }
        };
        let line = |out: &mut String, depth: usize, text: String| {
            indent(out, depth);
            out.push_str(&text);
            out.push('\n');
        };
        match &stmt.kind {
            StmtKind::Wait { on, until, timeout } => {
                out.push_str("wait");
                if !on.is_empty() {
                    out.push_str(" on");
                    for &e in on {
                        let _ = write!(out, " {}", self.expr(e));
                    }
                }
                if let Some(u) = until {
                    let _ = write!(out, " until {}", self.expr(*u));
                }
                if let Some(t) = timeout {
                    let _ = write!(out, " for {}", self.expr(*t));
                }
                out.push('\n');
            }
            StmtKind::Assert {
                condition,
                report,
                severity,
            } => {
                let _ = write!(out, "assert {}", self.expr(*condition));
                if let Some(r) = report {
                    let _ = write!(out, " report {}", self.expr(*r));
                }
                if let Some(s) = severity {
                    let _ = write!(out, " severity {}", self.expr(*s));
                }
                out.push('\n');
            }
            StmtKind::Report { message, severity } => {
                let _ = write!(out, "report {}", self.expr(*message));
                if let Some(s) = severity {
                    let _ = write!(out, " severity {}", self.expr(*s));
                }
                out.push('\n');
            }
            StmtKind::SignalAssign {
                target,
                guarded,
                delay,
                value,
            } => {
                let _ = write!(out, "signal-assign {}", self.expr(*target));
                if *guarded {
                    out.push_str(" guarded");
                }
                match delay {
                    Some(Delay::Transport) => out.push_str(" transport"),
                    Some(Delay::Inertial { reject: None }) => out.push_str(" inertial"),
                    Some(Delay::Inertial { reject: Some(r) }) => {
                        let _ = write!(out, " reject {} inertial", self.expr(*r));
                    }
                    None => {}
                }
                match value {
                    Waveforms::Simple(w) => {
                        let _ = writeln!(out, " <= {}", self.waveform(w));
                    }
                    Waveforms::Conditional(list) => {
                        out.push('\n');
                        for (w, c) in list {
                            let text = match c {
                                Some(c) => format!("{} when {}", self.waveform(w), self.expr(*c)),
                                None => format!("{} else", self.waveform(w)),
                            };
                            line(out, depth + 1, text);
                        }
                    }
                    Waveforms::Selected {
                        selector,
                        matching,
                        alternatives,
                    } => {
                        let q = if *matching { "?" } else { "" };
                        let _ = writeln!(out, " select{q} {}", self.expr(*selector));
                        for (w, c) in alternatives {
                            let text = format!("{} when {}", self.waveform(w), self.choices(c));
                            line(out, depth + 1, text);
                        }
                    }
                }
            }
            StmtKind::Force {
                target,
                mode,
                value,
            } => {
                let _ = write!(out, "force{} {}", force_mode(mode), self.expr(*target));
                self.values(out, value, depth, "<=");
            }
            StmtKind::Release { target, mode } => {
                let _ = writeln!(out, "release{} {}", force_mode(mode), self.expr(*target));
            }
            StmtKind::VariableAssign { target, value } => {
                let _ = write!(out, "variable-assign {}", self.expr(*target));
                self.values(out, value, depth, ":=");
            }
            StmtKind::Call(e) => {
                let _ = writeln!(out, "call {}", self.expr(*e));
            }
            StmtKind::If { branches } => {
                out.push_str("if\n");
                for (c, stmts) in branches {
                    let text = match c {
                        Some(c) => format!("when {}", self.expr(*c)),
                        None => "else".to_owned(),
                    };
                    line(out, depth + 1, text);
                    block(out, stmts, depth + 2);
                }
            }
            StmtKind::Case {
                matching,
                selector,
                alternatives,
            } => {
                let q = if *matching { "?" } else { "" };
                let _ = writeln!(out, "case{q} {}", self.expr(*selector));
                for (c, stmts) in alternatives {
                    line(out, depth + 1, format!("when {}", self.choices(c)));
                    block(out, stmts, depth + 2);
                }
            }
            StmtKind::Loop {
                scheme,
                body: stmts,
            } => {
                match scheme {
                    Scheme::Forever => out.push_str("loop\n"),
                    Scheme::While(c) => {
                        let _ = writeln!(out, "while {} loop", self.expr(*c));
                    }
                    Scheme::For { parameter, .. } => {
                        let decl = self.tree.decl(*parameter);
                        out.push_str("for ");
                        self.decl(out, decl, parameter.0 as usize);
                        out.push_str(" loop\n");
                    }
                }
                block(out, stmts, depth + 1);
            }
            StmtKind::Next { label, condition } | StmtKind::Exit { label, condition } => {
                let word = if matches!(stmt.kind, StmtKind::Next { .. }) {
                    "next"
                } else {
                    "exit"
                };
                out.push_str(word);
                if let Some(l) = label {
                    let _ = write!(out, " {l}");
                }
                if let Some(c) = condition {
                    let _ = write!(out, " when {}", self.expr(*c));
                }
                out.push('\n');
            }
            StmtKind::Return(e) => {
                out.push_str("return");
                if let Some(e) = e {
                    let _ = write!(out, " {}", self.expr(*e));
                }
                out.push('\n');
            }
            StmtKind::Null => out.push_str("null\n"),
            StmtKind::Process { .. } => out.push_str("process\n"),
            StmtKind::Block {
                guard,
                generic_map,
                port_map,
                body: stmts,
                ..
            } => {
                out.push_str("block");
                if let Some(g) = guard {
                    let _ = write!(out, " guard {}", self.expr(*g));
                }
                self.map(out, " generic map", generic_map.as_deref());
                self.map(out, " port map", port_map.as_deref());
                out.push('\n');
                block(out, stmts, depth + 1);
            }
            StmtKind::Instance {
                unit,
                generic_map,
                port_map,
            } => {
                out.push_str("instance ");
                match unit {
                    InstantiatedUnit::Component { name, keyword } => {
                        if *keyword {
                            out.push_str("component ");
                        }
                        out.push_str(&self.expr(*name));
                    }
                    InstantiatedUnit::Entity { name, architecture } => {
                        let _ = write!(out, "entity {}", self.expr(*name));
                        if let Some(a) = architecture {
                            let _ = write!(out, "({a})");
                        }
                    }
                    InstantiatedUnit::Configuration(c) => {
                        let _ = write!(out, "configuration {}", self.expr(*c));
                    }
                }
                self.map(out, " generic map", generic_map.as_deref());
                self.map(out, " port map", port_map.as_deref());
                out.push('\n');
            }
            StmtKind::InstanceOrCall(e) => {
                let _ = writeln!(out, "instance-or-call {}", self.expr(*e));
            }
            StmtKind::ForGenerate {
                parameter,
                body: stmts,
                ..
            } => {
                out.push_str("for-generate");
                if let (Some(p), Some((tree, exprs))) = (parameter, self.items) {
                    let items = Printer {
                        tree,
                        exprs: &exprs.exprs,
                        data: &exprs.decls,
                        region_data: &exprs.regions,
                        items: None,
                    };
                    out.push(' ');
                    items.decl(out, tree.decl(*p), p.0 as usize);
                }
                out.push('\n');
                block(out, stmts, depth + 1);
            }
            StmtKind::IfGenerate { alternatives } => {
                out.push_str("if-generate\n");
                for (c, region, stmts) in alternatives {
                    let label = self.alternative_label(*region);
                    let text = match c {
                        Some(c) => format!("when{label} {}", self.expr(*c)),
                        None => format!("else{label}"),
                    };
                    line(out, depth + 1, text);
                    block(out, stmts, depth + 2);
                }
            }
            StmtKind::CaseGenerate {
                selector,
                alternatives,
            } => {
                let _ = writeln!(out, "case-generate {}", self.expr(*selector));
                for (c, region, stmts) in alternatives {
                    let label = self.alternative_label(*region);
                    line(out, depth + 1, format!("when{label} {}", self.choices(c)));
                    block(out, stmts, depth + 2);
                }
            }
            StmtKind::Psl => out.push_str("psl\n"),
        }
    }

    fn alternative_label(&self, region: RegionId) -> String {
        match self.items.map(|(t, _)| &t.region(region).owner) {
            Some(Owner::Alternative { label: Some(l), .. }) => format!(" {l}:"),
            _ => String::new(),
        }
    }

    /// `symbol` is the assignment symbol of a simple assignment.
    fn values(&self, out: &mut String, value: &Values, depth: usize, symbol: &str) {
        match value {
            Values::Simple(e) => {
                let _ = writeln!(out, " {symbol} {}", self.expr(*e));
            }
            Values::Conditional(list) => {
                out.push('\n');
                for (v, c) in list {
                    indent(out, depth + 1);
                    match c {
                        Some(c) => {
                            let _ = writeln!(out, "{} when {}", self.expr(*v), self.expr(*c));
                        }
                        None => {
                            let _ = writeln!(out, "{} else", self.expr(*v));
                        }
                    }
                }
            }
            Values::Selected {
                selector,
                matching,
                alternatives,
            } => {
                let q = if *matching { "?" } else { "" };
                let _ = writeln!(out, " select{q} {}", self.expr(*selector));
                for (v, c) in alternatives {
                    indent(out, depth + 1);
                    let _ = writeln!(out, "{} when {}", self.expr(*v), self.choices(c));
                }
            }
        }
    }
}

fn force_mode(mode: &Option<crate::hir::ForceMode>) -> &'static str {
    match mode {
        Some(crate::hir::ForceMode::In) => " in",
        Some(crate::hir::ForceMode::Out) => " out",
        None => "",
    }
}

fn instances_text(instances: &Instances) -> String {
    match instances {
        Instances::Others => "others".to_owned(),
        Instances::All => "all".to_owned(),
        Instances::List(list) => list.iter().map(opt_name).collect::<Vec<_>>().join(", "),
    }
}

fn use_line(out: &mut String, u: &crate::hir::UseClause, depth: usize) {
    indent(out, depth);
    let word = if u.context { "context" } else { "use" };
    let names: Vec<String> = u
        .names
        .iter()
        .map(|n| match n {
            Some(segs) => segs
                .iter()
                .map(|s| match s {
                    Seg::Name(n) => n.to_string(),
                    Seg::All => "all".to_owned(),
                })
                .collect::<Vec<_>>()
                .join("."),
            None => "<missing>".to_owned(),
        })
        .collect();
    let _ = writeln!(out, "{} {word} {}", u.ordinal, names.join(", "));
}

/// Units of work for the iterative expression printer.
enum Task<'a> {
    Expr(ExprId),
    Text(&'static str),
    Owned(String),
    Assoc(&'a Assoc),
    Choices(&'a [Choice]),
    Signature(&'a Signature),
    Element(&'a ElementAssoc),
    Constraint(&'a Constraint),
    Resolution(&'a Resolution),
}

fn literal_text(l: &Literal) -> String {
    match l {
        Literal::Integer(i) => i.to_string(),
        Literal::Real(r) => format!("{:?}", r.value()),
        Literal::Char(c) => format!("'{c}'"),
        Literal::String(s) => format!("{s:?}"),
        Literal::BitString(s) => format!("b{s:?}"),
        Literal::Null => "null".to_owned(),
        Literal::Error => "<error>".to_owned(),
    }
}

/// Print tasks in order, expanding expressions into further tasks.
fn render<'a>(exprs: &'a [Expr], out: &mut String, tasks: Vec<Task<'a>>) {
    let mut stack: Vec<Task<'a>> = tasks.into_iter().rev().collect();
    while let Some(task) = stack.pop() {
        let mut next: Vec<Task<'a>> = Vec::new();
        match task {
            Task::Text(t) => out.push_str(t),
            Task::Owned(t) => out.push_str(&t),
            Task::Expr(id) => {
                let Some(expr) = exprs.get(id.0 as usize) else {
                    out.push_str("<missing>");
                    continue;
                };
                match expr {
                    Expr::Missing => out.push_str("<missing>"),
                    Expr::Literal(l) => out.push_str(&literal_text(l)),
                    Expr::Physical { value, unit } => {
                        next.push(Task::Owned(format!("(phys {} ", literal_text(value))));
                        next.push(Task::Expr(*unit));
                        next.push(Task::Text(")"));
                    }
                    Expr::Name(n) => out.push_str(n.as_str()),
                    Expr::Selected {
                        prefix,
                        suffix,
                        all,
                    } => {
                        next.push(Task::Expr(*prefix));
                        next.push(Task::Text("."));
                        next.push(Task::Owned(match (suffix, all) {
                            (_, true) => "all".to_owned(),
                            (Some(s), _) => s.to_string(),
                            (None, _) => "<missing>".to_owned(),
                        }));
                    }
                    Expr::Attribute {
                        prefix,
                        signature,
                        designator,
                    } => {
                        next.push(Task::Expr(*prefix));
                        if let Some(s) = signature {
                            next.push(Task::Signature(s));
                        }
                        next.push(Task::Text("'"));
                        next.push(Task::Owned(opt_name(designator)));
                    }
                    Expr::Apply { prefix, args } => {
                        next.push(Task::Text("(apply "));
                        next.push(Task::Expr(*prefix));
                        for a in args {
                            next.push(Task::Text(" "));
                            next.push(Task::Assoc(a));
                        }
                        next.push(Task::Text(")"));
                    }
                    Expr::External {
                        class,
                        path,
                        subtype,
                    } => {
                        let class = match class {
                            ExternalClass::Constant => "constant",
                            ExternalClass::Signal => "signal",
                            ExternalClass::Variable => "variable",
                        };
                        let mut p = String::new();
                        match path.kind {
                            PathKind::Package => p.push('@'),
                            PathKind::Absolute => p.push('.'),
                            PathKind::Relative(n) => {
                                for _ in 0..n {
                                    p.push_str("^.");
                                }
                            }
                        }
                        next.push(Task::Owned(format!("(external {class} {p}")));
                        for (i, seg) in path.segments.iter().enumerate() {
                            if i > 0 {
                                next.push(Task::Text("."));
                            }
                            next.push(Task::Owned(opt_name(&seg.name)));
                            if let Some(index) = seg.index {
                                next.push(Task::Text("("));
                                next.push(Task::Expr(index));
                                next.push(Task::Text(")"));
                            }
                        }
                        next.push(Task::Text(" "));
                        next.push(Task::Expr(*subtype));
                        next.push(Task::Text(")"));
                    }
                    Expr::Qualified { mark, operand } => {
                        next.push(Task::Text("(qualified "));
                        next.push(Task::Expr(*mark));
                        next.push(Task::Text(" "));
                        next.push(Task::Expr(*operand));
                        next.push(Task::Text(")"));
                    }
                    Expr::Allocator(e) => {
                        next.push(Task::Text("(new "));
                        next.push(Task::Expr(*e));
                        next.push(Task::Text(")"));
                    }
                    Expr::Aggregate(elements) => {
                        next.push(Task::Text("(aggregate"));
                        for e in elements {
                            next.push(Task::Text(" "));
                            next.push(Task::Element(e));
                        }
                        next.push(Task::Text(")"));
                    }
                    Expr::Paren(e) => {
                        next.push(Task::Text("(paren "));
                        next.push(Task::Expr(*e));
                        next.push(Task::Text(")"));
                    }
                    Expr::Unary { op, operand } => {
                        next.push(Task::Owned(format!("({} ", op.symbol())));
                        next.push(Task::Expr(*operand));
                        next.push(Task::Text(")"));
                    }
                    Expr::Binary { op, lhs, rhs } => {
                        next.push(Task::Owned(format!("({} ", op.symbol())));
                        next.push(Task::Expr(*lhs));
                        next.push(Task::Text(" "));
                        next.push(Task::Expr(*rhs));
                        next.push(Task::Text(")"));
                    }
                    Expr::Range {
                        left,
                        direction,
                        right,
                    } => {
                        next.push(Task::Text(match direction {
                            Direction::To => "(to ",
                            Direction::Downto => "(downto ",
                        }));
                        next.push(Task::Expr(*left));
                        next.push(Task::Text(" "));
                        next.push(Task::Expr(*right));
                        next.push(Task::Text(")"));
                    }
                    Expr::Subtype(s) => {
                        next.push(Task::Text("(subtype "));
                        if let Some(r) = &s.resolution {
                            next.push(Task::Text("(resolved "));
                            next.push(Task::Resolution(r));
                            next.push(Task::Text(") "));
                        }
                        next.push(Task::Expr(s.mark));
                        if let Some(c) = &s.constraint {
                            next.push(Task::Text(" "));
                            next.push(Task::Constraint(c));
                        }
                        next.push(Task::Text(")"));
                    }
                }
            }
            Task::Assoc(a) => {
                let actual = match &a.actual {
                    Actual::Expr(e) => Task::Expr(*e),
                    Actual::Inertial(e) => {
                        next.push(Task::Text("(inertial "));
                        next.push(Task::Expr(*e));
                        next.push(Task::Text(")"));
                        Task::Text("")
                    }
                    Actual::Open => Task::Text("open"),
                    Actual::Box => Task::Text("<>"),
                    Actual::Default => Task::Text("default"),
                };
                match a.formal {
                    Some(f) => {
                        let mut v = vec![Task::Text("(=> "), Task::Expr(f), Task::Text(" ")];
                        v.append(&mut next);
                        v.push(actual);
                        v.push(Task::Text(")"));
                        next = v;
                    }
                    None => next.push(actual),
                }
            }
            Task::Element(e) => match &e.choices {
                Some(c) => {
                    next.push(Task::Text("(=> "));
                    next.push(Task::Choices(c));
                    next.push(Task::Text(" "));
                    next.push(Task::Expr(e.value));
                    next.push(Task::Text(")"));
                }
                None => next.push(Task::Expr(e.value)),
            },
            Task::Choices(choices) => {
                if choices.len() != 1 {
                    next.push(Task::Text("(|"));
                }
                for (i, c) in choices.iter().enumerate() {
                    if i > 0 || choices.len() != 1 {
                        next.push(Task::Text(" "));
                    }
                    next.push(match c {
                        Choice::Expr(e) => Task::Expr(*e),
                        Choice::Others => Task::Text("others"),
                    });
                }
                if choices.len() != 1 {
                    next.push(Task::Text(")"));
                }
            }
            Task::Signature(s) => {
                next.push(Task::Text("["));
                for (i, &p) in s.params.iter().enumerate() {
                    if i > 0 {
                        next.push(Task::Text(", "));
                    }
                    next.push(Task::Expr(p));
                }
                if let Some(r) = s.result {
                    next.push(Task::Text(if s.params.is_empty() {
                        "return "
                    } else {
                        " return "
                    }));
                    next.push(Task::Expr(r));
                }
                next.push(Task::Text("]"));
            }
            Task::Resolution(r) => match r {
                Resolution::Function(f) => next.push(Task::Expr(*f)),
                Resolution::Element(inner) => {
                    next.push(Task::Text("(element "));
                    next.push(Task::Resolution(inner));
                    next.push(Task::Text(")"));
                }
                Resolution::Record(fields) => {
                    next.push(Task::Text("(record"));
                    for (name, r) in fields {
                        next.push(Task::Owned(format!(" ({} ", opt_name(name))));
                        next.push(Task::Resolution(r));
                        next.push(Task::Text(")"));
                    }
                    next.push(Task::Text(")"));
                }
                Resolution::Missing => next.push(Task::Text("<missing>")),
            },
            Task::Constraint(c) => match c {
                Constraint::Range(r) => {
                    next.push(Task::Text("(range "));
                    next.push(Task::Expr(*r));
                    next.push(Task::Text(")"));
                }
                Constraint::Array { index, element } => {
                    match index {
                        None => next.push(Task::Text("(index open)")),
                        Some(ranges) => {
                            next.push(Task::Text("(index"));
                            for &r in ranges {
                                next.push(Task::Text(" "));
                                next.push(Task::Expr(r));
                            }
                            next.push(Task::Text(")"));
                        }
                    }
                    if let Some(e) = element {
                        next.push(Task::Text(" "));
                        next.push(Task::Constraint(e));
                    }
                }
                Constraint::Record(fields) => {
                    next.push(Task::Text("(record"));
                    for (name, c) in fields {
                        next.push(Task::Owned(format!(" ({}", opt_name(name))));
                        match c {
                            Some(c) => {
                                next.push(Task::Text(" "));
                                next.push(Task::Constraint(c));
                            }
                            None => next.push(Task::Text(" <missing>")),
                        }
                        next.push(Task::Text(")"));
                    }
                    next.push(Task::Text(")"));
                }
            },
        }
        stack.extend(next.into_iter().rev());
    }
}
