//! Native tests of the index stage: unit lookup across libraries, failed
//! lookups repaired by new files, early cutoff for body-only edits, stable AST
//! ids and independent sessions.
use downto::api::{Dependency, Lookup, Session, UnitKind};
use downto::index::AstIdMap;
use downto::syntax::ast::{AstNode, SourceFile};
use downto::{Source, SourceId, dump, parse};

const PKG: &str = "\
package pkg is
  constant width : integer := 8;
  function f return integer;
end package;
package body pkg is
  function f return integer is
  begin
    return 1;
  end function;
end package body;
";

const USER: &str = "\
use work.pkg.all;
entity e is
end entity;
architecture rtl of e is
begin
end architecture;
";

fn codes(session: &Session) -> Vec<&'static str> {
    session
        .units()
        .diagnostics
        .iter()
        .map(|(_, d)| d.code)
        .collect()
}

#[test]
fn adding_a_missing_package_repairs_the_lookup() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "user.vhd", "work", USER);
    assert_eq!(codes(&s), ["DT0202"]);
    let report = s.units();
    let (path, d) = &report.diagnostics[0];
    assert_eq!(&**path, "user.vhd");
    assert_eq!(&USER[d.span.range.clone()], "pkg");
    assert_eq!(d.message, "no design unit work.pkg");
    s.take_executions();

    s.set_file(SourceId(2), "pkg.vhd", "work", PKG);
    assert!(codes(&s).is_empty());
    let runs = s.take_executions();
    // Only the new file is parsed and summarised; the user file is not.
    assert_eq!(runs.get("parse"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("file_units"), Some(&1), "{runs:?}");
    let report = s.units();
    let entity = report
        .units
        .iter()
        .find(|u| u.id.kind == UnitKind::Entity)
        .unwrap();
    assert_eq!(entity.deps.len(), 1);
    assert_eq!(entity.deps[0].to_string(), "work.pkg");

    // Removing the package brings the miss back.
    s.remove_file(SourceId(2));
    assert_eq!(codes(&s), ["DT0202"]);
}

#[test]
fn body_only_edit_keeps_unit_maps_and_dependents() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "pkg.vhd", "work", PKG);
    s.set_file(SourceId(2), "user.vhd", "work", USER);
    let before = s.units();
    assert!(before.diagnostics.is_empty(), "{:?}", before.diagnostics);
    s.take_executions();

    let edited = PKG.replace("return 1;", "return 1 + 2 * 3;");
    s.set_file(SourceId(1), "pkg.vhd", "work", edited.as_str());
    let after = s.units();
    let runs = s.take_executions();
    assert_eq!(runs.get("parse"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("file_units"), Some(&1), "{runs:?}");
    for query in ["library_units", "lookup_unit", "context_of", "secondaries"] {
        assert_eq!(runs.get(query), None, "{query} re-ran: {runs:?}");
    }
    // Same units and dependencies; only the body's end moved.
    let ids = |r: &downto::api::IndexReport| {
        r.units
            .iter()
            .map(|u| (u.id.clone(), u.deps.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&before), ids(&after));
    let body = |r: &downto::api::IndexReport| {
        r.units
            .iter()
            .find(|u| u.id.kind == UnitKind::PackageBody)
            .unwrap()
            .range
            .clone()
    };
    assert_eq!(body(&after).end, body(&before).end + 8);
}

#[test]
fn renaming_a_unit_reruns_its_dependents() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "pkg.vhd", "work", PKG);
    s.set_file(SourceId(2), "user.vhd", "work", USER);
    assert!(codes(&s).is_empty());
    s.take_executions();
    s.set_file(
        SourceId(1),
        "pkg.vhd",
        "work",
        PKG.replace("pkg", "other").as_str(),
    );
    assert_eq!(codes(&s), ["DT0202"]);
    let runs = s.take_executions();
    assert!(runs.get("library_units").is_some_and(|&n| n >= 1));
    assert!(runs.get("lookup_unit").is_some_and(|&n| n >= 1));
}

#[test]
fn moving_a_file_to_another_library_changes_lookups() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "pkg.vhd", "util", PKG);
    s.set_file(
        SourceId(2),
        "user.vhd",
        "work",
        "library util; use util.pkg.all; entity e is end;",
    );
    assert!(codes(&s).is_empty());
    assert!(matches!(s.lookup("UTIL", "Pkg"), Lookup::Found(id) if id.kind == UnitKind::Package));
    s.set_file(SourceId(1), "pkg.vhd", "work", PKG);
    assert_eq!(codes(&s), ["DT0202"]);
    assert_eq!(s.lookup("util", "pkg"), Lookup::Missing);
}

#[test]
fn lookups_report_duplicates_and_kinds() {
    let mut s = Session::default();
    s.set_file(
        SourceId(1),
        "a.vhd",
        "work",
        "entity a is end; package p is end;",
    );
    s.set_file(
        SourceId(2),
        "b.vhd",
        "work",
        "entity A is end; context c is end;",
    );
    assert_eq!(s.lookup("work", "a"), Lookup::Ambiguous(2));
    assert!(matches!(s.lookup("work", "p"), Lookup::Found(id) if id.kind == UnitKind::Package));
    assert_eq!(s.lookup("work", "c"), Lookup::WrongKind(UnitKind::Context));
    assert_eq!(s.lookup("work", "missing"), Lookup::Missing);
    assert_eq!(codes(&s), ["DT0201", "DT0201"]);
}

#[test]
fn secondaries_are_listed_by_name() {
    let mut s = Session::default();
    s.set_file(
        SourceId(1),
        "e.vhd",
        "work",
        "entity e is end; architecture b of e is begin end; architecture a of E is begin end;",
    );
    let Lookup::Found(entity) = s.lookup("work", "e") else {
        panic!("entity not found");
    };
    let names: Vec<String> = s
        .secondaries(&entity)
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(names, ["work.e(a)", "work.e(b)"]);
}

#[test]
fn external_libraries_turn_misses_into_dependencies() {
    let mut s = Session::default();
    s.set_file(
        SourceId(1),
        "e.vhd",
        "work",
        "library ieee; use ieee.std_logic_1164.all; entity e is end;",
    );
    assert_eq!(codes(&s), ["DT0202"]);
    s.set_external_libraries(&["IEEE"]);
    let report = s.units();
    assert!(report.diagnostics.is_empty());
    assert_eq!(
        report.units[0].deps,
        [Dependency::External {
            library: downto::base::Name::new("ieee"),
            name: downto::base::Name::new("std_logic_1164"),
        }]
    );
    assert_eq!(report.external.len(), 1);
}

#[test]
fn independent_sessions_agree_and_do_not_interfere() {
    let files = [
        ("pkg.vhd", "work", PKG),
        ("user.vhd", "work", USER),
        (
            "cfg.vhd",
            "work",
            "configuration c of e is for rtl end for; end;",
        ),
    ];
    let mut x = Session::default();
    let mut y = Session::default();
    for (i, (path, lib, text)) in files.iter().enumerate() {
        x.set_file(SourceId(i as u32), path, lib, *text);
        y.set_file(SourceId(10 - i as u32), path, lib, *text);
    }
    assert_eq!(dump::units(&x.units()), dump::units(&y.units()));
    assert!(x.units().diagnostics.is_empty());
    y.remove_file(SourceId(10));
    assert!(x.units().diagnostics.is_empty());
    assert!(!y.units().diagnostics.is_empty());
}

#[test]
fn results_outlive_edits_and_the_session() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "pkg.vhd", "work", PKG);
    let old = s.units();
    s.set_file(SourceId(1), "pkg.vhd", "work", "entity x is end;");
    let new = s.units();
    drop(s);
    assert_eq!(old.units[0].id.to_string(), "work.pkg");
    assert_eq!(new.units[0].id.to_string(), "work.x");
}

/// The id of the design unit named `name` in `text`.
fn unit_id(text: &str, name: &str) -> downto::index::FileAstId {
    let tree = parse(Source {
        id: SourceId(0),
        text,
    })
    .tree;
    let map = AstIdMap::from_tree(&tree);
    let file = SourceFile::cast(tree).unwrap();
    let unit = file
        .design_units()
        .filter_map(|d| d.library_unit())
        .find(|u| {
            u.name()
                .is_some_and(|t| t.text().eq_ignore_ascii_case(name))
        })
        .unwrap();
    map.id(unit.syntax()).unwrap()
}

#[test]
fn ast_ids_are_64_bit_hashes() {
    assert_eq!(std::mem::size_of::<downto::index::FileAstId>(), 8);
}

#[test]
fn ast_ids_survive_unrelated_edits() {
    let base = "entity a is end;\nentity b is end;\npackage p is constant c : integer := 1; end;\n";
    let b = unit_id(base, "b");
    let p = unit_id(base, "p");
    for edited in [
        // A unit inserted before, whitespace and a comment, an edit inside
        // another unit, and a case change of an unrelated name.
        format!("entity z is end;\n{base}"),
        base.replace("\n", "\n\n  -- note\n"),
        base.replace(":= 1", ":= 1 + 2"),
        base.replace("entity a", "entity A"),
    ] {
        assert_eq!(unit_id(&edited, "b"), b, "{edited}");
        assert_eq!(unit_id(&edited, "p"), p, "{edited}");
    }
    // Renaming a unit gives it a new id.
    assert_ne!(unit_id(&base.replace("entity b", "entity b2"), "b2"), b);
}

#[test]
fn ast_ids_distinguish_identical_items() {
    let text = "architecture rtl of e is signal s : bit; begin\n\
                x <= '0';\nx <= '0';\nu: process begin wait; end process;\nend;";
    let tree = parse(Source {
        id: SourceId(0),
        text,
    })
    .tree;
    let map = AstIdMap::from_tree(&tree);
    let ids: Vec<_> = tree
        .descendants()
        .filter(|n| downto::index::is_item(n.kind()))
        .map(|n| map.id(&n).unwrap())
        .collect();
    assert_eq!(ids.len(), 5);
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len());
    // The second assignment keeps its id when a declaration is added.
    let edited = text.replace("signal s : bit;", "signal s : bit; signal t : bit;");
    let tree2 = parse(Source {
        id: SourceId(0),
        text: &edited,
    })
    .tree;
    let map2 = AstIdMap::from_tree(&tree2);
    let assignments = |tree: &downto::SyntaxNode, map: &AstIdMap| -> Vec<_> {
        tree.descendants()
            .filter(|n| n.kind() == downto::SyntaxKind::ConcurrentSimpleSignalAssignment)
            .map(|n| map.id(&n).unwrap())
            .collect()
    };
    assert_eq!(assignments(&tree, &map), assignments(&tree2, &map2));
}
