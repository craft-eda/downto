//! Native tests of the index stage: unit lookup across libraries, failed
//! lookups repaired by new files, early cutoff for body-only edits, stable AST
//! ids and independent sessions.
use downto::api::{
    Dependency, FIRST_BUNDLED_FILE, Intrinsics, Lookup, Session, StdLibraries, UnitKind,
};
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
        "library vendor; use vendor.cells.all; entity e is end;",
    );
    assert_eq!(codes(&s), ["DT0202"]);
    s.set_external_libraries(&["VENDOR"]);
    let report = s.units();
    assert!(report.diagnostics.is_empty());
    assert_eq!(
        report.units[0].deps,
        [Dependency::External {
            library: downto::base::Name::new("vendor"),
            name: downto::base::Name::new("cells"),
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

const IEEE_USER: &str = "\
library ieee;
use ieee.numeric_std.all;
entity e is
end entity;
architecture rtl of e is
begin
end architecture;
";

fn found(lookup: Lookup) -> String {
    match lookup {
        Lookup::Found(id) => id.to_string(),
        other => format!("{other:?}"),
    }
}

#[test]
fn std_and_ieee_are_bundled_by_default() {
    let mut s = Session::default();
    assert_eq!(found(s.lookup("std", "standard")), "std.standard");
    assert_eq!(found(s.lookup("IEEE", "Numeric_Std")), "ieee.numeric_std");
    s.set_file(SourceId(1), "e.vhd", "work", IEEE_USER);
    let report = s.units();
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    // Only host units are listed in full; bundled units they reach are named.
    assert!(report.units.iter().all(|u| !u.bundled));
    let reached: Vec<String> = report.bundled.iter().map(ToString::to_string).collect();
    assert_eq!(
        reached,
        [
            "ieee.numeric_std",
            "ieee.std_logic_1164",
            "std.standard",
            "std.textio"
        ]
    );
    // The implicit `use std.standard.all` is an edge of its own.
    for unit in &report.units {
        assert_eq!(
            unit.implicit.as_ref().map(ToString::to_string).as_deref(),
            Some("std.standard"),
            "{}",
            unit.id
        );
        assert!(unit.deps.iter().all(|d| d.to_string() != "std.standard"));
    }
}

#[test]
fn bundled_files_have_reserved_ids_and_virtual_paths() {
    let s = Session::default();
    let report = s.all_units();
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    assert!(report.bundled.is_empty());
    let bundled: Vec<_> = report.units.iter().filter(|u| u.bundled).collect();
    // 25 files: three STD packages, two STD bodies, 22 IEEE design units
    // and their bodies.
    assert_eq!(bundled.len(), report.units.len());
    assert!(bundled.len() >= 25, "{}", bundled.len());
    for unit in &bundled {
        assert!(unit.file.0 >= FIRST_BUNDLED_FILE.0, "{}", unit.id);
        let prefix = format!("<{}>/", unit.id.library);
        assert!(unit.path.starts_with(&prefix), "{}", unit.path);
        assert_eq!(s.path(unit.file).as_deref(), Some(&*unit.path));
    }
    let standard = bundled.iter().find(|u| u.id.to_string() == "std.standard");
    assert_eq!(standard.map(|u| &*u.path), Some("<std>/standard.vhd"));
    assert!(standard.is_some_and(|u| u.implicit.is_none()));
    let body = bundled
        .iter()
        .find(|u| u.id.to_string() == "ieee.numeric_std body");
    assert_eq!(body.map(|u| &*u.path), Some("<ieee>/numeric_std-body.vhdl"));
}

#[test]
#[should_panic(expected = "reserved for bundled files")]
fn host_ids_in_the_bundled_range_are_rejected() {
    let mut s = Session::default();
    s.set_file(FIRST_BUNDLED_FILE, "e.vhd", "work", "entity e is end;");
}

#[test]
fn std_none_removes_the_bundled_files() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "e.vhd", "work", IEEE_USER);
    s.set_std(StdLibraries::None);
    assert_eq!(found(s.lookup("ieee", "numeric_std")), "Missing");
    let report = s.units();
    assert!(report.bundled.is_empty());
    let messages: Vec<&str> = report
        .diagnostics
        .iter()
        .map(|(_, d)| d.message.as_str())
        .collect();
    // One diagnostic for the missing STANDARD, not one per unit.
    assert_eq!(
        messages,
        [
            "no design unit ieee.numeric_std",
            "no package std.standard, which every design unit uses implicitly",
        ]
    );
    s.set_std(StdLibraries::Bundled);
    assert!(s.units().diagnostics.is_empty());
    assert_eq!(found(s.lookup("ieee", "numeric_std")), "ieee.numeric_std");
}

#[test]
fn bundled_files_are_not_reparsed_on_user_edits() {
    let mut s = Session::default();
    s.set_file(SourceId(1), "e.vhd", "work", IEEE_USER);
    s.units();
    // Every session of the process shares the parses of bundled files, so
    // whether this session parses them depends on what other tests ran
    // before; it summarises them in any case.
    let first = s.take_executions();
    assert!(first.get("parse").is_some_and(|&n| n >= 1), "{first:?}");
    assert!(first.get("file_units").is_some_and(|&n| n > 1), "{first:?}");
    let edited = IEEE_USER.replace("begin\n", "  signal s : bit;\nbegin\n");
    s.set_file(SourceId(1), "e.vhd", "work", edited);
    s.units();
    let runs = s.take_executions();
    assert_eq!(runs.get("parse"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("file_units"), Some(&1), "{runs:?}");
    assert_eq!(runs.get("library_units"), None, "{runs:?}");
    // A new host file is parsed alone, too.
    s.set_file(SourceId(2), "p.vhd", "work", PKG);
    s.units();
    let runs = s.take_executions();
    assert_eq!(runs.get("parse"), Some(&1), "{runs:?}");
}

#[test]
fn bundled_sessions_agree_whatever_the_order_of_settings() {
    let mut x = Session::default();
    x.set_file(SourceId(1), "e.vhd", "work", IEEE_USER);
    x.set_file(SourceId(2), "p.vhd", "work", PKG);
    let mut y = Session::default();
    y.set_std(StdLibraries::None);
    y.set_file(SourceId(7), "p.vhd", "work", PKG);
    y.set_file(SourceId(3), "e.vhd", "work", IEEE_USER);
    y.set_std(StdLibraries::Bundled);
    assert_eq!(dump::units(&x.units()), dump::units(&y.units()));
    assert_eq!(dump::units(&x.all_units()), dump::units(&y.all_units()));
}

#[test]
fn host_duplicates_of_bundled_units_are_reported_at_the_host_copy() {
    let mut s = Session::default();
    s.set_file(
        SourceId(1),
        "mine.vhd",
        "ieee",
        "package numeric_std is end;",
    );
    let report = s.units();
    let [(path, d)] = &report.diagnostics[..] else {
        panic!("{:?}", report.diagnostics);
    };
    assert_eq!((&**path, d.code), ("mine.vhd", "DT0201"));
    let [(span, note)] = &d.related[..] else {
        panic!("{:?}", d.related);
    };
    assert_eq!(note, "also declared here (bundled)");
    assert_eq!(
        s.path(span.source).as_deref(),
        Some("<ieee>/numeric_std.vhdl")
    );
    assert!(matches!(
        s.lookup("ieee", "numeric_std"),
        Lookup::Ambiguous(2)
    ));
}

#[test]
fn bundled_paths_are_unknown_while_standard_libraries_are_off() {
    let mut s = Session::default();
    assert_eq!(
        s.path(FIRST_BUNDLED_FILE).as_deref(),
        Some("<std>/standard.vhd")
    );
    s.set_std(StdLibraries::None);
    assert_eq!(s.path(FIRST_BUNDLED_FILE), None);
}

#[test]
fn bundled_libraries_are_never_external() {
    let mut s = Session::default();
    s.set_file(
        SourceId(1),
        "e.vhd",
        "work",
        "use std.textoi.all; entity e is end;",
    );
    s.set_external_libraries(&["std", "ieee"]);
    let report = s.units();
    assert!(report.external.is_empty(), "{:?}", report.external);
    assert_eq!(codes(&s), ["DT0202"]);
    // Without the bundled libraries the declaration applies again.
    s.set_std(StdLibraries::None);
    assert!(codes(&s).is_empty());
}

/// Bundled libraries are indexed from their manifest: a design that uses
/// only STD_LOGIC_1164 parses the host file, that package, STANDARD, which
/// every unit reaches, and TEXTIO, which the package uses: no other file.
#[test]
fn only_the_bundled_files_a_design_reaches_are_parsed() {
    let mut s = Session::default();
    s.set_file(
        SourceId(1),
        "e.vhd",
        "work",
        IEEE_USER.replace("numeric_std", "std_logic_1164"),
    );
    let report = s.units();
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    let reached: Vec<String> = report.bundled.iter().map(ToString::to_string).collect();
    assert_eq!(
        reached,
        ["ieee.std_logic_1164", "std.standard", "std.textio"]
    );
    // Bundled results are shared by every session of the process, so a
    // bundled file summarised before need not be parsed again.
    let runs = s.take_executions();
    assert_eq!(runs.get("file_units"), Some(&4), "{runs:?}");
    assert!(
        runs.get("parse").is_some_and(|&n| (1..=4).contains(&n)),
        "{runs:?}"
    );
}

/// A design that calls a function of NUMERIC_STD with static actuals.
const NUMERIC_CALL: &str = "\
library ieee;
use ieee.numeric_std.all;
entity e is
end entity;
architecture rtl of e is
  constant c : unsigned(7 downto 0) := to_unsigned(7, 8);
begin
end architecture;
";

fn evaluated(intrinsics: Intrinsics) -> (Session, String) {
    let mut s = Session::default();
    s.set_intrinsics(intrinsics);
    s.set_file(SourceId(1), "e.vhd", "work", NUMERIC_CALL);
    let report = s.eval(false);
    (s, dump::eval(&report, None))
}

/// Every session of a process shares the parse and the lowering of each
/// bundled unit and body it reaches: a session that analyses a design some
/// session analysed before computes none of them itself, still runs the
/// queries that take them, and reports the same.
#[test]
fn a_second_session_reuses_the_bundled_parses_and_lowerings() {
    for intrinsics in [Intrinsics::On, Intrinsics::Off] {
        let (first, first_dump) = evaluated(intrinsics);
        assert!(first_dump.contains("c = \"00000111\""), "{first_dump}");
        first.take_bundled_computations();
        let (second, second_dump) = evaluated(intrinsics);
        assert_eq!(first_dump, second_dump);
        let computed = second.take_bundled_computations();
        assert!(computed.is_empty(), "{intrinsics:?}: {computed:?}");
        // The queries still run, and take the shared results.
        let runs = second.take_executions();
        for query in ["file_units", "lower_unit"] {
            assert!(runs.get(query).is_some_and(|&n| n > 1), "{query}: {runs:?}");
        }
    }
}
