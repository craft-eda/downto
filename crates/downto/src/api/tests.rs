//! Tests of internal queries through a session.
use super::Session;
use crate::SourceId as FileId;
use crate::hir::{DeclId, DeclKind, item_tree};
use crate::index::{UnitSource, file_units};
use crate::resolve::{DeclKey, table_query};
use std::collections::BTreeMap;

/// Every named declaration of the first unit of a file, described by its
/// designator and, for a subprogram, the name of its first parameter and,
/// for an enumeration literal, its type: descriptions that the edits below
/// keep unique and unchanged.
fn keys(text: &str) -> BTreeMap<String, DeclKey> {
    let mut s = Session::default();
    s.set_file(FileId(0), "p.vhd", "work", text);
    let (db, file) = (&s.db, s.files[&FileId(0)]);
    let ast = file_units(db, file).units[0].ast;
    let t = table_query(db, file, ast, None);
    let tree = item_tree(db, UnitSource { file, ast });
    let types: BTreeMap<String, String> = tree
        .decls
        .iter()
        .filter(|d| matches!(d.kind, DeclKind::Type(_)))
        .filter_map(|d| Some((format!("{:?}", d.src), d.name.clone()?.as_str().to_owned())))
        .collect();
    let mut out = BTreeMap::new();
    for (i, decl) in tree.decls.iter().enumerate() {
        let Some(key) = t.key(DeclId(i as u32)) else {
            continue;
        };
        let mut what = key.name.as_str().to_owned();
        match decl.kind {
            DeclKind::Subprogram { .. } => {
                if let Some(p) = tree.parameters(DeclId(i as u32)).first() {
                    what.push_str(&format!(" ({})", tree.decl(*p).name.as_ref().unwrap()));
                }
            }
            DeclKind::EnumLiteral => {
                what.push_str(&format!(" of {}", types[&format!("{:?}", decl.src)]));
            }
            _ => {}
        }
        assert!(out.insert(what.clone(), key.clone()).is_none(), "{what}");
    }
    out
}

/// Declaration identities do not depend on the order of homographs.
#[test]
fn inserting_a_homograph_keeps_the_identities_of_the_others() {
    let before = "package p is
  type t1 is (red, green);
  function f (a : integer) return integer;
  procedure f (c : t1);
  constant k : integer := 0;
end package;
";
    let after = before
        .replace(
            "  type t1",
            "  type t0 is (green, blue);\n  function f (b : boolean) return integer;\n  type t1",
        )
        .replace("  procedure f", "  procedure f (d : t0);\n  procedure f");
    let (old, new) = (keys(before), keys(&after));
    assert_eq!(new.len(), old.len() + 7);
    for (what, key) in &old {
        assert_eq!(new.get(what), Some(key), "{what}");
    }
}
