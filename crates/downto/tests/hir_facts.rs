//! Item tree facts that name resolution and typing read without syntax or
//! declaration expressions: generate alternatives linked to their statement,
//! generic maps in package and subprogram headers, and subprogram profiles
//! as type mark paths.
use downto::SourceId;
use downto::api::{HirReport, HirUnit, Session};
use downto::base::Name;
use downto::hir::{
    DeclId, DeclKind, GenerateKind, ItemTree, LabelClass, ListKind, Mark, Mode, ObjectClass, Owner,
    Seg, Src,
};
use std::sync::Arc;

fn report(files: &[(&str, &str)]) -> HirReport {
    let mut s = Session::default();
    for (i, (path, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, "work", *text);
    }
    let r = s.hir();
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    r
}

fn unit<'a>(r: &'a HirReport, kind: &str, name: &str) -> &'a HirUnit {
    r.units
        .iter()
        .find(|u| format!("{:?}", u.id.kind) == kind && u.id.to_string().contains(name))
        .unwrap_or_else(|| panic!("no {kind} {name}"))
}

fn id(tree: &ItemTree, name: &str) -> DeclId {
    DeclId(
        tree.decls
            .iter()
            .position(|d| d.name == Some(Name::new(name)))
            .unwrap_or_else(|| panic!("no declaration {name}")) as u32,
    )
}

fn mark(segs: &[&str]) -> Option<Mark> {
    Some(Mark {
        path: Some(segs.iter().map(|s| Seg::Name(Name::new(s))).collect()),
    })
}

const GENERATES: &str = "entity e is
  generic (n : integer := 1);
end entity;
architecture a of e is
begin
  g1 : if c1 : n = 1 generate
    signal s : bit;
  begin
  elsif n = 2 generate
  else c3 : generate
  end generate;
  g2 : case n generate
    when w1 : 1 =>
    when others =>
  end generate;
end architecture;
";

#[test]
fn alternatives_know_their_generate_statement() {
    let r = report(&[("e.vhd", GENERATES)]);
    let t = &unit(&r, "Architecture", "work.e").tree;
    let alternatives: Vec<_> = (0..t.regions.len() as u32)
        .map(downto::hir::RegionId)
        .filter(|&r| matches!(t.region(r).owner, Owner::Alternative { .. }))
        .collect();
    assert_eq!(alternatives.len(), 5);
    let facts: Vec<_> = alternatives
        .iter()
        .map(|&r| t.alternative(r).expect("alternative").clone())
        .collect();
    let summary: Vec<_> = facts
        .iter()
        .map(|a| (a.label.clone().unwrap().to_string(), a.kind, a.position))
        .collect();
    assert_eq!(
        summary,
        [
            ("g1".to_owned(), GenerateKind::If, 0),
            ("g1".to_owned(), GenerateKind::If, 1),
            ("g1".to_owned(), GenerateKind::If, 2),
            ("g2".to_owned(), GenerateKind::Case, 0),
            ("g2".to_owned(), GenerateKind::Case, 1),
        ]
    );
    // The statement is the AST id its label declaration carries.
    for a in &facts {
        let label = t.decl(id(t, a.label.as_ref().unwrap().as_str()));
        assert_eq!(label.kind, DeclKind::Label(LabelClass::Generate));
        assert_eq!(label.src, Src::Ast(a.statement));
    }
    assert!(t.alternative(ItemTree::ROOT).is_none());
}

#[test]
fn headers_record_generic_maps() {
    let r = report(&[(
        "p.vhd",
        "package mp is
  generic (n : natural);
  generic map (n => 4);
end package;
package outer is
  package inner is
    generic (m : natural);
    generic map (m => 2);
  end package;
  package plain is
    generic (m : natural);
  end package;
  function g generic (type t) generic map (t => bit) parameter (x : t) return t;
  function h generic (type t) parameter (x : t) return t;
end package;
",
    )]);
    let mp = &unit(&r, "Package", "work.mp").tree;
    assert!(mp.has_generic_map(ItemTree::ROOT));
    let t = &unit(&r, "Package", "work.outer").tree;
    assert!(!t.has_generic_map(ItemTree::ROOT));
    let region = |name: &str| t.decl(id(t, name)).region.unwrap();
    assert!(t.has_generic_map(region("inner")));
    assert!(!t.has_generic_map(region("plain")));
    assert!(t.has_generic_map(region("g")));
    assert!(!t.has_generic_map(region("h")));
}

#[test]
fn subprogram_profiles_are_type_mark_paths() {
    let r = report(&[(
        "p.vhd",
        "package p is
  function f (constant a, b : in work.types.word; signal s : out bit) return ieee.std_logic_1164.std_ulogic;
  procedure q (variable v : inout integer range 0 to 7; x : bit_vector(3 downto 0); y : t'base);
  procedure none;
end package;
",
    )]);
    let t = &unit(&r, "Package", "work.p").tree;
    let f = id(t, "f");
    assert_eq!(
        t.decl(f).mark,
        mark(&["ieee", "std_logic_1164", "std_ulogic"])
    );
    let params: Vec<_> = t
        .parameters(f)
        .into_iter()
        .map(|d| {
            let d = t.decl(d);
            let DeclKind::InterfaceObject {
                list, class, mode, ..
            } = d.kind
            else {
                panic!("{d:?}")
            };
            assert_eq!(list, ListKind::Parameter);
            (
                d.name.clone().unwrap().to_string(),
                class,
                mode,
                d.mark.clone(),
            )
        })
        .collect();
    assert_eq!(
        params,
        [
            (
                "a".to_owned(),
                ObjectClass::Constant,
                Mode::In,
                mark(&["work", "types", "word"])
            ),
            (
                "b".to_owned(),
                ObjectClass::Constant,
                Mode::In,
                mark(&["work", "types", "word"])
            ),
            (
                "s".to_owned(),
                ObjectClass::Signal,
                Mode::Out,
                mark(&["bit"])
            ),
        ]
    );
    let q = id(t, "q");
    assert_eq!(t.decl(q).mark, None);
    let marks: Vec<_> = t
        .parameters(q)
        .into_iter()
        .map(|d| t.decl(d).mark.clone())
        .collect();
    // A constraint is not part of the mark; an attribute is not a path.
    assert_eq!(
        marks,
        [
            mark(&["integer"]),
            mark(&["bit_vector"]),
            Some(Mark { path: None })
        ]
    );
    assert!(t.parameters(id(t, "none")).is_empty());
}

fn trees(text: &str, edits: &[(&str, &str)]) -> Vec<(bool, String)> {
    let mut s = Session::default();
    s.set_file(SourceId(0), "x.vhd", "work", text);
    let before: Vec<Arc<ItemTree>> = s.hir().units.iter().map(|u| u.tree.clone()).collect();
    edits
        .iter()
        .map(|(old, new)| {
            assert!(text.contains(old), "{old}");
            s.set_file(SourceId(0), "x.vhd", "work", text.replacen(old, new, 1));
            let after: Vec<Arc<ItemTree>> = s.hir().units.iter().map(|u| u.tree.clone()).collect();
            (before == after, format!("{old} -> {new}"))
        })
        .collect()
}

#[test]
fn facts_change_only_with_the_declarations_they_describe() {
    let text = "package p is
  generic (n : natural);
  generic map (n => 4);
  function f (a : integer) return bit;
end package;
package body p is
  function f (a : integer) return bit is
  begin
    return '0';
  end;
end package body;
entity e is end;
architecture a of e is
begin
  g : if c : true generate
    s : assert true;
  else generate
  end generate;
end;
";
    let kept = [
        ("return '0';", "return '1';"),
        ("(n => 4)", "(n => 5)"),
        ("s : assert true;", "s : assert false;"),
        ("if c : true", "if c : false"),
    ];
    for (equal, edit) in trees(text, &kept) {
        assert!(equal, "{edit} changed an item tree");
    }
    let changed = [
        ("  generic map (n => 4);\n", ""),
        ("f (a : integer) return bit;", "f (a : natural) return bit;"),
        (
            "f (a : integer) return bit;",
            "f (a : integer) return boolean;",
        ),
        ("f (a : integer)", "f (signal a : integer)"),
        ("  else generate\n", ""),
        ("g : if", "h : if"),
    ];
    for (equal, edit) in trees(text, &changed) {
        assert!(!equal, "{edit} left the item trees equal");
    }
}

/// Alias and subprogram instantiation signatures record their marks, so an
/// alias of an overloaded subprogram resolves from the item tree alone.
#[test]
fn signatures_record_their_marks() {
    let r = report(&[(
        "p.vhd",
        "package p is
  alias plus is \"+\" [work.p.vec, work.p.vec return integer];
  alias put is write [line, t'base];
  alias s is sig;
  procedure sw is new swap [bit, bit];
end package;
",
    )]);
    let t = &unit(&r, "Package", "work.p").tree;
    let plus = t.decl(id(t, "plus")).signature.clone().unwrap();
    assert_eq!(
        plus.params,
        [
            mark(&["work", "p", "vec"]).unwrap(),
            mark(&["work", "p", "vec"]).unwrap()
        ]
    );
    assert_eq!(plus.result, mark(&["integer"]));
    let put = t.decl(id(t, "put")).signature.clone().unwrap();
    assert_eq!(put.params, [mark(&["line"]).unwrap(), Mark { path: None }]);
    assert_eq!(put.result, None);
    assert_eq!(t.decl(id(t, "s")).signature, None);
    let sw = t.decl(id(t, "sw")).signature.clone().unwrap();
    assert_eq!(
        sw.params,
        [mark(&["bit"]).unwrap(), mark(&["bit"]).unwrap()]
    );
}
