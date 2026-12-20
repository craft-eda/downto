//! Language items: the declarations of STD.STANDARD and
//! IEEE.STD_LOGIC_1164 whose meaning the language defines, such as BOOLEAN
//! for conditions and BIT for the logical operators of arrays.
//!
//! They are found by declaration: the root declaration of that name in the
//! package STANDARD of library STD, or STD_LOGIC_1164 of library IEEE. A
//! declaration of the same name anywhere else is an ordinary declaration,
//! and a name visible at a use site never decides what a language item is.
//! The items of STD.STANDARD are looked up once per project; an item of
//! STD_LOGIC_1164 is recognised from its own declaration, so a design that
//! never names library IEEE never has to index it.
use crate::base::Name;
use crate::db::{Db, Project};
use crate::hir::{DeclKind, ItemTree, TypeKind};
use crate::index::UnitKind;
use crate::index::{Expect, UnitLookup, lookup_unit};
use crate::resolve::{Arena, DeclKey, table_query, unit_id};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// A predefined declaration the analyser needs to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lang {
    Boolean,
    Bit,
    Character,
    SeverityLevel,
    Integer,
    Real,
    Time,
    DelayLength,
    Natural,
    Positive,
    String,
    BooleanVector,
    BitVector,
    IntegerVector,
    RealVector,
    TimeVector,
    FileOpenKind,
    FileOpenStatus,
    StdUlogic,
    StdUlogicVector,
}

const STANDARD: &[(Lang, &str)] = &[
    (Lang::Boolean, "boolean"),
    (Lang::Bit, "bit"),
    (Lang::Character, "character"),
    (Lang::SeverityLevel, "severity_level"),
    (Lang::Integer, "integer"),
    (Lang::Real, "real"),
    (Lang::Time, "time"),
    (Lang::DelayLength, "delay_length"),
    (Lang::Natural, "natural"),
    (Lang::Positive, "positive"),
    (Lang::String, "string"),
    (Lang::BooleanVector, "boolean_vector"),
    (Lang::BitVector, "bit_vector"),
    (Lang::IntegerVector, "integer_vector"),
    (Lang::RealVector, "real_vector"),
    (Lang::TimeVector, "time_vector"),
    (Lang::FileOpenKind, "file_open_kind"),
    (Lang::FileOpenStatus, "file_open_status"),
];

const STD_LOGIC_1164: &[(Lang, &str)] = &[
    (Lang::StdUlogic, "std_ulogic"),
    (Lang::StdUlogicVector, "std_ulogic_vector"),
];

/// The language items of a project, by item and by declaration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LangItems {
    pub items: BTreeMap<Lang, DeclKey>,
    pub by_key: HashMap<(Arena, Name), Lang>,
}

impl LangItems {
    pub fn key(&self, lang: Lang) -> Option<&DeclKey> {
        self.items.get(&lang)
    }

    /// The item a declaration is, if any. Declarations seen through a
    /// package instance are never language items.
    pub fn of(&self, key: &DeclKey) -> Option<Lang> {
        if key.instance.is_some() {
            return None;
        }
        let lang = *self.by_key.get(&(key.arena, key.name.clone()))?;
        (self.items.get(&lang) == Some(key)).then_some(lang)
    }
}

/// Find the language items of the project.
#[salsa::tracked(returns(clone))]
pub fn lang_items_query(db: &dyn Db, project: Project) -> Arc<LangItems> {
    db.note_execution("lang_items");
    let mut out = LangItems::default();
    for (library, package, list) in [("std", "standard", STANDARD)] {
        let UnitLookup::Found(_, unit) = lookup_unit(
            db,
            project,
            Name::new(library),
            Expect::Package,
            Name::new(package),
            None,
        ) else {
            continue;
        };
        let tree = crate::hir::item_tree(db, unit);
        let table = table_query(db, unit.file, unit.ast, None);
        for &(lang, name) in list {
            let name = Name::new(name);
            let found = tree.decls.iter().enumerate().find(|(i, d)| {
                d.name.as_ref() == Some(&name)
                    && tree.region_of_decl(crate::hir::DeclId(*i as u32)) == ItemTree::ROOT
                    && matches!(
                        d.kind,
                        DeclKind::Subtype
                            | DeclKind::Type(
                                TypeKind::Enumeration
                                    | TypeKind::Range
                                    | TypeKind::Physical
                                    | TypeKind::Array { .. }
                            )
                    )
            });
            if let Some((i, _)) = found
                && let Some(key) = table.key(crate::hir::DeclId(i as u32))
            {
                out.by_key.insert((key.arena, key.name.clone()), lang);
                out.items.insert(lang, key.clone());
            }
        }
    }
    Arc::new(out)
}

/// The item of IEEE.STD_LOGIC_1164 a type declaration is, if any: a root
/// declaration of that package named as the item.
pub fn ieee_item(db: &dyn Db, key: &DeclKey) -> Option<Lang> {
    if key.instance.is_some() || !key.region.is_empty() || key.which != Default::default() {
        return None;
    }
    let lang = STD_LOGIC_1164
        .iter()
        .find(|(_, n)| key.name.as_str() == *n)
        .map(|&(l, _)| l)?;
    let Arena::Unit(unit) = key.arena else {
        return None;
    };
    let id = unit_id(db, unit)?;
    (id.kind == UnitKind::Package
        && id.library.as_str() == "ieee"
        && id.primary.as_str() == "std_logic_1164"
        && id.secondary.is_none())
    .then_some(lang)
}
