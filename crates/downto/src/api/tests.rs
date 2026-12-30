//! Tests of internal queries through a session.
use super::Session;
use crate::SourceId as FileId;
use crate::hir::{DeclId, DeclKind, item_tree};
use crate::index::{Declared, UnitSource, file_units, from_manifest};
use crate::resolve::{Arena, DeclKey, table_query};
use downto_testdata::pool;
use std::collections::BTreeMap;

mod ahead;
mod statics;

/// One input of a test over many: a name and its files, as path, library and
/// text.
type Input = (String, Vec<(String, String, String)>);

/// The corpus designs as inputs.
fn corpus_inputs(root: &std::path::Path) -> Vec<Input> {
    let dir = root.join("corpus");
    let designs = downto_testdata::corpus::load(&dir.join("manifest.txt"), &dir)
        .unwrap_or_else(|e| panic!("{e}"));
    designs
        .into_iter()
        .map(|d| {
            let files = d.files.into_iter().map(|f| (f.path, f.library, f.text));
            (d.name, files.collect())
        })
        .collect()
}

/// `session` with the files of `input` as its only host files, from id 0.
/// The files of the previous input are removed first, so the new ones are
/// new inputs, analysed as in a fresh session; what was analysed of the
/// bundled libraries is kept.
fn load<'s>(session: &'s mut Session, input: &Input) -> &'s Session {
    let old: Vec<FileId> = session.files.keys().copied().collect();
    for id in old {
        session.remove_file(id);
    }
    for (i, (path, library, text)) in input.1.iter().enumerate() {
        session.set_file(FileId(i as u32), path, library, text.as_str());
    }
    session
}

/// Every named declaration of the first unit of a file, described by its
/// designator and, for a subprogram, the name of its first parameter and,
/// for an enumeration literal, its type: descriptions that the edits below
/// keep unique and unchanged.
fn keys(text: &str) -> BTreeMap<String, DeclKey> {
    unit_keys(text, 0)
}

fn unit_keys(text: &str, unit: usize) -> BTreeMap<String, DeclKey> {
    let mut s = Session::default();
    s.set_file(FileId(0), "p.vhd", "work", text);
    let (db, file) = (&s.db, s.files[&FileId(0)]);
    let ast = file_units(db, file).units()[unit].ast;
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

/// The same for the subprogram bodies of a package body and the
/// declarations inside them.
#[test]
fn inserting_a_body_keeps_the_identities_of_the_other_bodies() {
    let before = "package p is
  function f (a : integer) return integer;
  function f (c : bit) return integer;
end package;
package body p is
  function f (a : integer) return integer is
  begin
    return a;
  end function;
  function f (c : bit) return integer is
  begin
    return 0;
  end function;
end package body;
";
    let after = before.replace(
        "package body p is\n",
        "package body p is\n  function f (b : boolean) return integer is\n  begin\n    return 1;\n  end function;\n",
    );
    let (old, new) = (unit_keys(before, 1), unit_keys(&after, 1));
    assert_eq!(new.len(), old.len() + 2);
    for (what, key) in &old {
        assert_eq!(new.get(what), Some(key), "{what}");
    }
}

/// The manifest of every bundled file lists exactly the design units its
/// parse indexes, with the same kinds, names, entities, positions and AST
/// ids, so indexing a bundled library without parsing it gives the same
/// unit map. A manifest that lists units out of order, or that omits one,
/// is told apart.
#[test]
fn bundled_manifests_match_the_parsed_units() {
    let s = Session::default();
    let db = &s.db;
    assert_eq!(s.bundled.len(), 27);
    for &file in &s.bundled {
        let path = file.path(db);
        let manifest = file.manifest(db).unwrap();
        let parsed: Vec<Declared> = file_units(db, file)
            .units()
            .iter()
            .map(Declared::of_stub)
            .collect();
        assert_eq!(from_manifest(&manifest), Some(parsed), "{path}");
        let mut reversed = manifest.to_vec();
        reversed.reverse();
        let shorter = &manifest[..manifest.len() - 1];
        for wrong in [&reversed[..], shorter] {
            if wrong != &manifest[..] {
                assert_ne!(from_manifest(wrong), from_manifest(&manifest), "{path}");
            }
        }
    }
}

/// Name resolution exposes what typing needs without re-deriving it: the
/// place of each name use, the visibility of each candidate there and the
/// declaration each body completes.
#[test]
fn resolution_exposes_places_visibility_and_completions() {
    use crate::hir::{BodyId, bodies};
    use crate::resolve::{Arena, Def, Res, Visibility, candidates_at, resolved};
    let text = "package p is
  function g (x : integer) return integer;
  type pt is protected
    procedure m;
  end protected;
end package;
package body p is
  function g (x : integer) return integer is
  begin
    return x;
  end function;
  type pt is protected body
    procedure m is
    begin
    end procedure;
  end protected body;
  function outer return integer is
    function g (x : integer) return integer is
    begin
      return x + 1;
    end function;
  begin
    return g(1);
  end function;
end package body;
";
    let mut s = Session::default();
    s.set_file(FileId(0), "p.vhd", "work", text);
    let (db, project, file) = (&s.db, s.project, s.files[&FileId(0)]);
    let stubs = file_units(db, file);
    let units = stubs.units();
    let (package, body) = (
        UnitSource {
            file,
            ast: units[0].ast,
        },
        UnitSource {
            file,
            ast: units[1].ast,
        },
    );
    // The bodies of the package body complete the package's declarations.
    let specs = &resolved(db, project, Arena::Unit(body)).specs;
    let completed: Vec<(String, Arena)> = specs
        .iter()
        .map(|(b, s)| (format!("{}->{}", b.name, s.name), s.arena))
        .collect();
    assert!(
        completed.contains(&("g->g".to_owned(), Arena::Unit(package))),
        "{completed:?}"
    );
    assert!(
        completed.contains(&("pt->pt".to_owned(), Arena::Unit(package))),
        "{completed:?}"
    );
    // The call of g in the body of outer: its place, and both g visible
    // there, the nested one deeper.
    let outer = bodies(db, body)
        .iter()
        .copied()
        .find(|b| {
            matches!(b, BodyId::Subprogram(..))
                && resolved(db, project, Arena::Body(*b))
                    .uses
                    .iter()
                    .any(|u| u.name.as_str() == "g")
        })
        .expect("the body of outer");
    let r = resolved(db, project, Arena::Body(outer));
    let call = r.uses.iter().find(|u| u.name.as_str() == "g").unwrap();
    assert!(
        matches!(&call.res, Res::Overloaded(d) if d.len() == 2),
        "{:?}",
        call.res
    );
    let at = call.at.expect("the place of the call");
    let seen = candidates_at(db, project, at.scope, at.pos, &call.name);
    let depth = |arena: &dyn Fn(&Arena) -> bool| {
        seen.iter()
            .find_map(|c| match (&c.def, c.visibility) {
                (Def::Decl(k), Visibility::Direct(d)) if arena(&k.arena) => Some(d),
                _ => None,
            })
            .expect("a direct candidate")
    };
    let nested = depth(&|a| matches!(a, Arena::Body(_)));
    let enclosing = depth(&|a| *a == Arena::Unit(package));
    assert!(nested > enclosing, "{seen:?}");
}

/// Unknown is contagious: in every complete context of the corpus and of
/// the overload table, taking any one operand as unknown defers the whole
/// context, with no fact typed and no diagnostic in it.
#[test]
fn an_unknown_operand_defers_its_whole_context() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let check = |s: &Session, problems: &mut Vec<String>| {
        crate::infer::contagion::check(&s.db, s.project, problems)
    };
    let mut inputs = corpus_inputs(&root);
    let designs = inputs.len();
    let mut cases = 0;
    let mut files: Vec<_> = std::fs::read_dir(root.join("overloads"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for case in text.split("\n-- CASE: ").skip(1) {
            cases += 1;
            let file = ("t.vhd".to_owned(), "work".to_owned(), format!("-- {case}"));
            inputs.push((format!("{} case {cases}", f.display()), vec![file]));
        }
    }
    let checked = pool::map(
        &inputs,
        |(n, _)| n.clone(),
        Session::default,
        |s, input| {
            let mut problems = Vec::new();
            let contexts = check(load(s, input), &mut problems);
            (contexts, problems)
        },
    );
    let contexts: usize = checked.iter().map(|(c, _)| c).sum();
    let problems: Vec<String> = checked.into_iter().flat_map(|(_, p)| p).collect();
    println!("{designs} designs and {cases} table cases: {contexts} contexts checked");
    assert!(contexts > 10_000, "{contexts}");
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems[..problems.len().min(40)].join("\n")
    );
}

/// The declarations of the bundled IEEE packages that have an intrinsic,
/// per package: every function of a row of the table is found, and no
/// declaration of another package or of a user is.
#[test]
fn intrinsics_bind_to_bundled_declarations() {
    let mut s = Session::default();
    let user = "library ieee; use ieee.std_logic_1164.all;
        package numeric_std is
          type UNRESOLVED_UNSIGNED is array (NATURAL range <>) of STD_ULOGIC;
          function TO_UNSIGNED (ARG, SIZE : NATURAL) return UNRESOLVED_UNSIGNED;
          function \"+\" (L, R : UNRESOLVED_UNSIGNED) return UNRESOLVED_UNSIGNED;
        end package;";
    s.set_file(FileId(0), "u.vhd", "ieee", user);
    let db = &s.db;
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    let mut user_found = 0;
    let files: Vec<_> = s
        .bundled
        .iter()
        .copied()
        .chain([s.files[&FileId(0)]])
        .collect();
    for file in files {
        for stub in file_units(db, file).units().iter() {
            let unit = UnitSource {
                file,
                ast: stub.ast,
            };
            let Some(id) = crate::resolve::unit_id(db, unit) else {
                continue;
            };
            let t = table_query(db, file, stub.ast, None);
            let tree = item_tree(db, unit);
            for i in 0..tree.decls.len() {
                let Some(key) = t.key(DeclId(i as u32)) else {
                    continue;
                };
                if crate::eval::intrinsic_of(db, key).is_some() {
                    if file == s.files[&FileId(0)] {
                        user_found += 1;
                    } else {
                        *found
                            .entry(format!("{}.{}", id.library, id.primary))
                            .or_default() += 1;
                    }
                }
            }
        }
    }
    println!("{found:#?}");
    assert_eq!(user_found, 0);
    // MATH_REAL: SIGN, CEIL, FLOOR, ROUND, TRUNC, "MOD", REALMAX, REALMIN.
    // NUMERIC_STD and NUMERIC_BIT: "+" 10, "-" 11, "*" 6, "abs" 1, six
    // relational operators 36, TO_INTEGER 2, TO_UNSIGNED 2, TO_SIGNED 2,
    // RESIZE 4, shift and rotate functions 8, shift operators 12. The
    // unsigned packages: "+" 5, "-" 5, "*" 3, relational 18, TO_INTEGER 1,
    // RESIZE 2, shift and rotate functions 4, shift operators 2 (STD) or 6
    // (BIT), conversions to a vector 4 (STD) or 2 (BIT). STD_LOGIC_1164:
    // six logical operators on two scalars, two vectors, a vector and a
    // scalar both ways, and as reductions 30, "not" 2, shifts 4, To_bit,
    // To_bitvector, To_StdULogic, four vector conversions, To_X01, To_X01Z
    // and To_UX01 of four argument types 12, TO_01 4, "??" 1, Is_X 2.
    let expected = [
        ("ieee.math_real", 8),
        ("ieee.numeric_bit", 94),
        ("ieee.numeric_bit_unsigned", 46),
        ("ieee.numeric_std", 94),
        ("ieee.numeric_std_unsigned", 44),
        ("ieee.std_logic_1164", 62),
    ];
    let got: Vec<(&str, usize)> = found.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(got, expected);
}

/// A call evaluated within the package that declares the called function,
/// or within its body, runs the body, which is not elaborated yet when the
/// package is (LRM 14.4.2.1): no intrinsic applies there, and only there.
#[test]
fn no_intrinsic_applies_within_its_own_package() {
    let mut s = Session::default();
    s.set_file(
        FileId(0),
        "p.vhd",
        "work",
        "library ieee; use ieee.numeric_std.all;
        package p is constant c : unsigned := to_unsigned(1, 4); end package;",
    );
    let db = &s.db;
    let mut units = BTreeMap::new();
    let mut key = None;
    let files: Vec<_> = s
        .bundled
        .iter()
        .copied()
        .chain([s.files[&FileId(0)]])
        .collect();
    for file in files {
        for stub in file_units(db, file).units().iter() {
            let unit = UnitSource {
                file,
                ast: stub.ast,
            };
            let Some(id) = crate::resolve::unit_id(db, unit) else {
                continue;
            };
            let name = format!("{}.{} {:?}", id.library, id.primary, id.kind);
            if name == "ieee.numeric_std Package" {
                let t = table_query(db, file, stub.ast, None);
                let tree = item_tree(db, unit);
                key = (0..tree.decls.len())
                    .filter_map(|i| t.key(DeclId(i as u32)))
                    .find(|k| {
                        k.name.as_str() == "to_unsigned"
                            && crate::eval::intrinsic_of(db, k).is_some()
                    })
                    .cloned();
            }
            units.insert(name, Arena::Unit(unit));
        }
    }
    let key = key.expect("TO_UNSIGNED of NUMERIC_STD");
    let within = |name: &str| crate::eval::in_own_package(db, units[name], &key);
    assert!(within("ieee.numeric_std Package"));
    assert!(within("ieee.numeric_std PackageBody"));
    assert!(!within("ieee.std_logic_1164 Package"));
    assert!(!within("ieee.numeric_bit PackageBody"));
    assert!(!within("work.p Package"));
}
/// Static evaluation and the static classification of typing agree (LRM
/// 9.4): every constant evaluation computes is classified as static, and
/// as globally static exactly when evaluation calls it so, over the corpus
/// and the bundled libraries.
#[test]
fn evaluated_constants_are_classified_static() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut problems = Vec::new();
    let s = Session::default();
    let (mut local, mut global) = crate::eval::agree::check(&s.db, s.project, true, &mut problems);
    let mut inputs = corpus_inputs(&root);
    // The classification fixtures, with a primary of each kind.
    let fixtures = root.join("lit/static");
    let mut paths: Vec<_> = std::fs::read_dir(&fixtures)
        .unwrap_or_else(|e| panic!("{}: {e}", fixtures.display()))
        .map(|e| e.unwrap().path())
        .collect();
    paths.sort();
    for path in &paths {
        let text = std::fs::read_to_string(path).unwrap();
        let Some((_, source)) = text.split_once("-- FILE: t.vhd\n") else {
            panic!("{}: no FILE line", path.display());
        };
        let file = ("t.vhd".to_owned(), "work".to_owned(), source.to_owned());
        inputs.push((path.display().to_string(), vec![file]));
    }
    let checked = pool::map(
        &inputs,
        |(n, _)| n.clone(),
        Session::default,
        |s, input| {
            let s = load(s, input);
            let mut problems = Vec::new();
            let (l, g) = crate::eval::agree::check(&s.db, s.project, false, &mut problems);
            (l, g, problems)
        },
    );
    for (l, g, p) in checked {
        local += l;
        global += g;
        problems.extend(p);
    }
    println!("{local} locally and {global} globally static constants agree");
    assert!(local > 300 && global > 40, "{local} {global}");
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems[..problems.len().min(40)].join("\n")
    );
}

/// A field or a number of digits as large as NATURAL allows is charged
/// before any text that long is formed: each case stops at the limit
/// (DT0408) having formed no text longer than the limit on elements.
#[test]
fn padding_is_charged_before_it_is_formed() {
    let cases = [
        "constant c : string := justify(\"a\", right, natural'high);",
        "constant c : natural := f(0);",
        "constant c : natural := g(0);",
        "constant c : natural := h(0);",
        "constant c : natural := k(0);",
        "constant c : string := to_string(1.0, natural'high);",
    ];
    let body = "\
use std.textio.all;
package p is
  function f(x : natural) return natural;
  impure function g(x : natural) return natural;
  impure function h(x : natural) return natural;
  impure function k(x : natural) return natural;
end package;
package body p is
  function f(x : natural) return natural is
  begin
    return justify(\"a\", left, natural'high)'length;
  end function;
  impure function g(x : natural) return natural is
    variable l : line;
  begin
    write(l, 'a', left, natural'high);
    return l'length;
  end function;
  impure function h(x : natural) return natural is
    variable l : line;
  begin
    write(l, 1.0, right, 0, natural'high);
    return l'length;
  end function;
  impure function k(x : natural) return natural is
    variable l : line;
  begin
    hwrite(l, x\"1\", right, natural'high);
    return l'length;
  end function;
end package body;
";
    for case in cases {
        crate::eval::PADDED_LONGEST.with(|c| c.set(0));
        let src = format!(
            "{body}use std.textio.all;\nuse work.p.all;\npackage u is\n  {case}\nend package;\n"
        );
        let mut s = Session::default();
        s.set_file(FileId(0), "p.vhd", "work", src.as_str());
        let report = s.eval(false);
        let text = crate::dump::eval(&report, Some(("work", "u")));
        let codes: Vec<_> = report
            .exprs
            .types
            .diagnostics
            .iter()
            .map(|(_, d)| d.code.to_string())
            .collect();
        assert!(text.contains("c : deferred (limit)"), "{case}\n{text}");
        assert_eq!(codes, ["DT0408"], "{case}");
        let longest = crate::eval::PADDED_LONGEST.with(std::cell::Cell::get);
        assert!(longest < 1 << 25, "{case}: formed {longest} characters");
    }
}

/// The regions of a configuration declaration that lie in the block
/// configuration of an external block (LRM 3.4.2): that block
/// configuration, the items it holds and those nested in them, but not the
/// configuration's root, the block configuration of the root block, a
/// component configuration that holds the external one, or the block
/// configuration of an internal block and its items.
#[test]
fn regions_in_external_block_configurations() {
    use crate::hir::Owner;
    use crate::resolve::ScopeId;
    let text = "\
entity mid is end entity;
architecture rtl of mid is
  component c is end component;
begin
  g : for i in 0 to 1 generate
    x : c;
  end generate;
end architecture;
entity top is end entity;
architecture rtl of top is
  component mid is end component;
  component c is end component;
begin
  m : mid;
  b : block begin y : c; end block;
end architecture;
configuration cfg of top is
  for rtl
    for m : mid
      use entity work.mid(rtl);
      for rtl
        for g
          for x : c
          end for;
        end for;
      end for;
    end for;
    for b
      for y : c
      end for;
    end for;
  end for;
end configuration;
";
    let mut s = Session::default();
    s.set_file(FileId(0), "t.vhd", "work", text);
    let (db, file) = (&s.db, s.files[&FileId(0)]);
    let ast = file_units(db, file).units().last().unwrap().ast;
    let unit = UnitSource { file, ast };
    let tree = item_tree(db, unit);
    let describe = |r: usize| {
        let mut path = Vec::new();
        let mut cur = Some(crate::hir::RegionId(r as u32));
        while let Some(c) = cur {
            let region = tree.region(c);
            match &region.owner {
                Owner::BlockConfiguration { name, .. } => {
                    path.push(format!("for {}", name.as_ref().map_or("?", |n| n.as_str())));
                }
                Owner::ComponentConfiguration { .. } => path.push("cc".to_owned()),
                Owner::Unit(_) => path.push("unit".to_owned()),
                _ => path.push("other".to_owned()),
            }
            cur = region.parent;
        }
        path.reverse();
        path.join(" / ")
    };
    let found: Vec<(String, bool)> = (0..tree.regions.len())
        .map(|r| {
            let scope = ScopeId {
                arena: Arena::Unit(unit),
                region: crate::hir::RegionId(r as u32),
            };
            (
                describe(r),
                crate::resolve::in_external_configuration(db, scope),
            )
        })
        .collect();
    let expected: Vec<(String, bool)> = [
        ("unit", false),
        ("unit / for rtl", false),
        ("unit / for rtl / cc", false),
        ("unit / for rtl / cc / for rtl", true),
        ("unit / for rtl / cc / for rtl / for g", true),
        ("unit / for rtl / cc / for rtl / for g / cc", true),
        ("unit / for rtl / for b", false),
        ("unit / for rtl / for b / cc", false),
    ]
    .iter()
    .map(|(d, e)| ((*d).to_owned(), *e))
    .collect();
    let mut found = found;
    found.sort();
    let mut expected = expected;
    expected.sort();
    assert_eq!(found, expected);
    // Not a configuration declaration: never.
    let arch = file_units(db, file).units()[1].ast;
    let scope = ScopeId {
        arena: Arena::Unit(UnitSource { file, ast: arch }),
        region: crate::hir::ItemTree::ROOT,
    };
    assert!(!crate::resolve::in_external_configuration(db, scope));
}

/// Two library package bodies whose deferred constants read each other:
/// the parts wait for each other, and elaboration gives up one read. With
/// a fault that never gives a read up, the part waits again for the same
/// need without progress; elaboration stops there with the internal error
/// DT0469 at the declaration that waits, instead of going on without end,
/// in release builds as well.
#[test]
fn library_elaboration_without_progress_stops() {
    let text = "\
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p1 is
  constant c1 : integer := << constant .top.u.c : integer >>;
  constant d : integer;
end package;
package p2 is
  constant d : integer;
end package;
package body p1 is
  constant d : integer := work.p2.d + c1;
end package body;
package body p2 is
  constant d : integer := work.p1.d * 10;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.d;
  constant r2 : integer := work.p2.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
";
    // Each elaboration runs on its own thread and must end within the
    // time limit, so a broken bound fails the test instead of hanging it.
    let elab = |faulty: bool| {
        let (send, recv) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut s = Session::default();
            s.set_file(FileId(0), "t.vhd", "work", text);
            crate::eval::NEVER_GIVE_UP.with(|f| f.set(faulty));
            let report = s.elab(&crate::elab::ElabRequest::new("work", "top"));
            let report = report.expect("root");
            let found = report
                .diagnostics
                .iter()
                .map(|(_, d)| {
                    let at = &text[d.span.range.clone()];
                    format!("{} {}: {}", d.code, at, d.message)
                })
                .collect::<Vec<_>>();
            let _ = send.send(found);
        });
        recv.recv_timeout(std::time::Duration::from_secs(120))
            .expect("elaboration ends within the time limit, without a panic")
    };
    let found = elab(false);
    assert!(
        found.len() == 1 && found[0].starts_with("DT0468 "),
        "{found:?}"
    );
    let found = elab(true);
    assert!(
        found.iter().any(
            |d| d.starts_with("DT0469 constant d : integer := work.p2.d + c1;: internal error")
        ),
        "{found:?}"
    );
    assert!(found.iter().all(|d| !d.starts_with("DT0468")), "{found:?}");
}

/// A generic package of a unit denotes a library instance by its
/// declaration, and an instance declared within a design entity by its
/// uninstantiated package and generics (LRM 6.5.5, 14.3.3.5). The request
/// gives the root neither, so the header is made here.
#[test]
fn a_generic_package_has_its_actual_in_the_design() {
    use crate::design::{
        GenericKind, Init, Known, PackageActual as Shown, Segment, Unit, Value, design_unit_query,
    };
    use crate::elab::{Generic, Header};
    use crate::eval::PackageActual;
    use crate::resolve::{Container, unit_id};
    let text = "package late is constant c : integer; end package;
package body late is constant c : integer := 6; end package body;
package word is
  generic (type data_t; n : integer; bad : positive := 0);
  subtype t is bit_vector(n - 1 downto 0);
end package;
package w6 is new work.word generic map (data_t => bit, n => work.late.c);
entity top is
  generic (package w is new work.word generic map (<>));
end entity;
architecture rtl of top is begin end architecture;
entity around is end entity;
architecture rtl of around is
begin
  u : entity work.top generic map (w => work.w6);
end architecture;
";
    let mut s = Session::default();
    s.set_file(FileId(0), "t.vhd", "work", text);
    let req = crate::elab::ElabRequest::new("work", "around");
    let root = crate::elab::report_with(&s.db, s.project, &req, true)
        .unwrap()
        .root;
    let root = root.unwrap();
    let header = root.nodes[1].header.clone();
    let limits = crate::design::Limits {
        policy: req.arch_default,
        instances: req.max_instances,
    };
    assert!(matches!(header.generics[0].1, Generic::Package(_)));
    let file = header.entity.file;
    let site = crate::index::file_units(&s.db, file)
        .units()
        .iter()
        .map(|u| crate::index::UnitSource { file, ast: u.ast })
        .find(|u| unit_id(&s.db, *u).is_some_and(|i| i.primary.as_str() == "w6"))
        .map(Container::Unit)
        .unwrap();
    let unit = |actual| {
        let mut generics = header.generics.to_vec();
        generics[0].1 = Generic::Package(actual);
        let header = Header {
            generics: generics.into(),
            ..header.clone()
        };
        let lowered = design_unit_query(
            &s.db,
            s.project,
            header,
            Vec::new().into(),
            crate::elab::Cut::default(),
            limits,
        );
        lowered.unwrap().unit.clone()
    };
    let path = |unit: &Unit, d: crate::design::DeclarationId| -> Vec<String> {
        let path = &unit.declarations[d.index()].path;
        path.iter()
            .map(|s| match s {
                Segment::Name { name, .. } => name.to_string(),
                other => format!("{other:?}"),
            })
            .collect()
    };

    let library = unit(PackageActual::Named(site.clone()));
    let GenericKind::Package(Known::Known(Shown::Library(d))) = &library.generics[0].kind else {
        panic!("{:?}", library.generics);
    };
    assert_eq!(path(&library, *d), ["w6"]);

    // The instance waits for a deferred constant, so elaboration gives it
    // its values as it does for an instance of a block.
    let instance = crate::eval::library_instance_query(&s.db, s.project, site).unwrap();
    let local = unit(PackageActual::Elaborated(instance));
    let GenericKind::Package(Known::Known(Shown::Local { package, generics })) =
        &local.generics[0].kind
    else {
        panic!("{:?}", local.generics);
    };
    assert_eq!(path(&local, *package), ["word"]);
    let [data, n, bad] = generics.as_slice() else {
        panic!("{generics:?}");
    };
    let GenericKind::Type(Known::Known(t)) = data.kind else {
        panic!("{data:?}");
    };
    let mark = local.types[t.index()].mark.unwrap();
    assert_eq!(local.expanded_name(mark), "std.standard.bit");
    let init = |g: &crate::design::Generic| match g.kind {
        GenericKind::Constant(o) => local.objects[o.index()].init.clone(),
        _ => None,
    };
    let six = Init::Value(Known::Known(Value::Integer(6)));
    assert_eq!(init(n), Some(six));
    assert!(matches!(init(bad), Some(Init::Value(Known::Unknown(_)))));
}

/// A generic package named by another denotes the instance that one does (LRM
/// 6.5.5), so headers with the same values differ where the instances do: an
/// instance has its own declarations (LRM 4.9), whether or not a value of
/// theirs tells.
#[test]
fn generic_packages_of_equal_values_are_the_instances_they_denote() {
    use crate::elab::{ArchDefault, ChildKind, Header, elab_block_query};
    let text = "package h is
  generic (n : natural);
  constant c : natural := n;
end package;
package g is
  generic (n : natural);
  package i is new work.h generic map (n => n);
end package;
entity mid is
  generic (package q is new work.h generic map (<>));
end entity;
architecture a of mid is begin end architecture;
entity outer is
  generic (package q is new work.g generic map (<>));
end entity;
architecture a of outer is
begin
  m : entity work.mid generic map (q => q.i);
end architecture;
entity top is
  generic (k : natural := 3);
end entity;
architecture a of top is
  package j1 is new work.g generic map (n => k);
  package j2 is new work.g generic map (n => k);
begin
  s1 : entity work.outer generic map (q => j1);
  s2 : entity work.outer generic map (q => j2);
  s3 : entity work.outer generic map (q => j1);
end architecture;
";
    let mut s = Session::default();
    s.set_file(FileId(0), "t.vhd", "work", text);
    let req = crate::elab::ElabRequest::new("work", "top");
    let root = crate::elab::report(&s.db, s.project, &req).unwrap().root;
    let within = |header: &Header| -> Vec<Header> {
        let block = elab_block_query(
            &s.db,
            s.project,
            header.clone(),
            ArchDefault::default(),
            1000,
        );
        let children = block.region.children.iter();
        children
            .map(|c| match &c.kind {
                ChildKind::Instance { header, .. } => header.clone(),
                other => panic!("{other:?}"),
            })
            .collect()
    };
    let inner: Vec<Header> = within(&root.unwrap().header)
        .iter()
        .flat_map(&within)
        .collect();
    assert_eq!(inner.len(), 3);
    assert_ne!(inner[0], inner[1]);
    assert_eq!(inner[0], inner[2]);
}

/// The names that identify the declarations of the design unit `name`.
fn names_of(s: &Session, name: &str) -> Vec<String> {
    let files = s.project.files(&s.db);
    let units = files.iter().flat_map(|&file| {
        let units = file_units(&s.db, file);
        let units: Vec<UnitSource> = units
            .units()
            .iter()
            .map(|u| UnitSource { file, ast: u.ast })
            .collect();
        units
    });
    let is =
        |u: &UnitSource| crate::resolve::unit_id(&s.db, *u).is_some_and(|i| i.to_string() == name);
    let unit = units.into_iter().find(is).unwrap();
    crate::design::declaration_names(&s.db, s.project, unit)
}

/// Every overloadable declaration has its signature in its identity (LRM
/// 4.5.3), with the types its own generic list declares by their place there.
#[test]
fn overloaded_declarations_are_named_by_signature() {
    let text = "package of_type is
  generic (type t);
  type vec is array (natural range <>) of t;
end package;
package p is
  type color is (red, green);
  type light is (red, amber);
  function f (c : color) return light;
  procedure f (c : color; n : natural);
  alias g is f[color return light];
  function h generic (type t; package v is new work.of_type generic map (t => t))
    parameter (x : v.vec; n : positive) return t;
  function h generic (type t; type u) parameter (x : t) return t;
  function h generic (type u; type t) parameter (x : t) return t;
  function f (c : missing) return light;
  function f (c : color; d : missing) return light;
end package;
";
    let mut s = Session::default();
    s.set_file(FileId(0), "t.vhd", "work", text);
    let names = names_of(&s, "work.p");
    let own: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| n.matches('.').count() < 3 || n.contains('['))
        .filter(|n| !n.contains("].") && !n.contains("]#2."))
        .collect();
    let expected = [
        "work.p.color",
        "work.p.red[return work.p.color]",
        "work.p.green[return work.p.color]",
        "work.p.light",
        "work.p.red[return work.p.light]",
        "work.p.amber[return work.p.light]",
        "work.p.f[work.p.color return work.p.light]",
        "work.p.f[work.p.color, std.standard.integer]",
        "work.p.g[work.p.color return work.p.light]",
        "work.p.h[<v.vec>, std.standard.integer return <t>]",
        "work.p.h[<t> return <t>]",
        "work.p.h[<t> return <t>]#2",
        "work.p.f[?]",
        "work.p.f[?]#2",
    ];
    assert_eq!(own, expected);
}

/// The declarations of the bundled packages, which hold many overloads, have
/// distinct identities, and none needs a number.
#[test]
fn names_identify_the_declarations_of_the_bundled_packages() {
    let s = Session::default();
    for unit in [
        "std.standard",
        "std.textio",
        "ieee.std_logic_1164",
        "ieee.numeric_std",
        "ieee.fixed_generic_pkg",
    ] {
        let names = names_of(&s, unit);
        let distinct: std::collections::HashSet<&String> = names.iter().collect();
        assert_eq!(names.len(), distinct.len(), "{unit}");
        let numbered: Vec<&String> = names.iter().filter(|n| n.contains("]#")).collect();
        assert!(numbered.is_empty(), "{unit}: {numbered:?}");
        assert!(names.len() > 20, "{unit}");
    }
}

/// Each level of an expression costs typing a bounded part of the stack. A
/// test that types what the limit accepts on a small stack only fails once
/// nothing is left; this one fails when the margin shrinks. The bounds are a
/// tenth above what a level takes. A form of expression that needs large
/// locals keeps them in a function of its own, as in `Engine::check_inner`,
/// instead of in the frame of every level.
#[test]
fn typing_an_expression_keeps_a_stack_margin() {
    let deep = 60;
    // The bytes for each level that typing recurses, one or two of them for
    // each level of the source.
    let forms: [(&str, &str, &str, usize); 7] = [
        ("parentheses", "(", ")", 2760),
        ("sign", "-(", ")", 3630),
        ("operand", "1 + (", ")", 3630),
        ("call", "f(", ")", 5900),
        ("qualified", "integer'(", ")", 2760),
        ("conversion", "integer(", ")", 6400),
        ("aggregate", "r'(a => 1, b => ", ").b", 3700),
    ];
    let mut over = Vec::new();
    for (form, open, close, most) in forms {
        let x = open.repeat(deep) + "1" + &close.repeat(deep);
        let text = format!(
            "package p is
  type r is record a, b : integer; end record;
  function f (x : integer) return integer;
  constant c : integer := {x};
end package;
"
        );
        let typed = move || {
            let mut s = Session::default();
            s.set_file(FileId(0), "p.vhd", "work", text);
            crate::infer::stack::take();
            s.exprs(false, &[]);
            crate::infer::stack::take()
        };
        let thread = std::thread::Builder::new()
            .stack_size(16 << 20)
            .spawn(typed);
        let (bytes, depth) = thread.unwrap().join().unwrap().expect("typing recurses");
        assert!(depth as usize >= deep, "{form}: typed {depth} levels deep");
        println!("{form}: {bytes} bytes for each of {depth} levels");
        if bytes > most {
            over.push(format!("{form}: {bytes} bytes, at most {most}"));
        }
    }
    assert!(over.is_empty(), "for each level: {over:?}");
}
