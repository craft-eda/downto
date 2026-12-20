//! Facts the item tree and bodies expose for name resolution: name paths of
//! instances and aliases, unit targets, body scopes, interface list
//! ordinals, identifier list ordinals, guard signals and character
//! literal designators.
use downto::SourceId;
use downto::api::{HirBody, HirReport, HirUnit, Session};
use downto::base::Name;
use downto::hir::{
    BodyId, DeclKind, EntryKind, Expr, ItemTree, LabelClass, Literal, Owner, Seg, Src, Target,
};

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

fn decl<'a>(tree: &'a ItemTree, name: &str) -> &'a downto::hir::Decl {
    tree.decls
        .iter()
        .find(|d| d.name == Some(Name::new(name)))
        .unwrap_or_else(|| panic!("no declaration {name}"))
}

fn path(segs: &[&str]) -> Option<Vec<Seg>> {
    Some(
        segs.iter()
            .map(|s| match *s {
                "all" => Seg::All,
                s if s.starts_with('\'') => Seg::Name(Name::character(s)),
                s => Seg::Name(Name::new(s)),
            })
            .collect(),
    )
}

#[test]
fn instances_and_aliases_record_their_name_paths() {
    let r = report(&[(
        "p.vhd",
        r#"
package p is
  package q is new work.gp generic map (t => bit);
  package q2 is new lib.gp;
  alias plus is std.standard."+" [integer, integer return integer];
  alias lit is work.pkg.'a';
  alias hi : bit_vector(3 downto 0) is c(7 downto 4);
  alias whole is c;
  function f is new work.g.h generic map (t => bit);
  procedure s is new swap [bit, bit];
end package;
package gen is
  generic (package ip is new work.gp generic map (<>));
end package;
"#,
    )]);
    let t = &unit(&r, "Package", "work.p").tree;
    let target = |n: &str| decl(t, n).target.clone();
    assert_eq!(
        target("q"),
        Some(Target {
            path: path(&["work", "gp"]),
            generic_map: true,
            signature: false
        })
    );
    assert_eq!(target("q2").unwrap().path, path(&["lib", "gp"]));
    assert!(!target("q2").unwrap().generic_map);
    let plus = target("plus").unwrap();
    assert_eq!(plus.path, path(&["std", "standard", "\"+\""]));
    assert!(plus.signature);
    assert_eq!(target("lit").unwrap().path, path(&["work", "pkg", "'a'"]));
    assert_eq!(target("hi").unwrap().path, None);
    assert_eq!(target("whole").unwrap().path, path(&["c"]));
    assert_eq!(target("f").unwrap().path, path(&["work", "g", "h"]));
    assert!(target("f").unwrap().generic_map);
    assert!(target("s").unwrap().signature);
    let g = &unit(&r, "Package", "work.gen").tree;
    assert_eq!(
        decl(g, "ip").target.clone().unwrap().path,
        path(&["work", "gp"])
    );
    // Declarations that name nothing have no target.
    assert_eq!(
        decl(g, "ip").kind,
        DeclKind::InterfacePackage {
            actuals: downto::hir::PackageActuals::Box
        }
    );
}

#[test]
fn units_record_the_unit_they_extend_or_instantiate() {
    let r = report(&[
        (
            "e.vhd",
            "entity e is end;\narchitecture a of work.e is begin end;\n",
        ),
        ("p.vhd", "package p is end;\npackage body p is end;\n"),
        ("i.vhd", "package i is new work.gp generic map (n => 1);\n"),
        ("c.vhd", "configuration c of e is for a end for; end;\n"),
    ]);
    let target = |kind: &str, name: &str| unit(&r, kind, name).tree.target.clone();
    assert_eq!(target("Entity", "work.e"), None);
    assert_eq!(
        target("Architecture", "work.e").unwrap().path,
        path(&["work", "e"])
    );
    assert_eq!(target("PackageBody", "work.p").unwrap().path, path(&["p"]));
    let i = target("PackageInstance", "work.i").unwrap();
    assert_eq!(i.path, path(&["work", "gp"]));
    assert!(i.generic_map);
    assert_eq!(
        target("Configuration", "work.c").unwrap().path,
        path(&["e"])
    );
}

fn all_bodies(r: &HirReport) -> Vec<&HirBody> {
    fn walk<'a>(b: &'a HirBody, out: &mut Vec<&'a HirBody>) {
        out.push(b);
        for n in &b.nested {
            walk(n, out);
        }
    }
    let mut out = Vec::new();
    for u in &r.units {
        for b in &u.bodies {
            walk(b, &mut out);
        }
    }
    out
}

#[test]
fn bodies_know_their_enclosing_body_region_and_declaration() {
    let r = report(&[(
        "p.vhd",
        r#"
package p is
  type counter is protected
    procedure inc;
  end protected;
end package;
package body p is
  type counter is protected body
    procedure inc is begin end;
  end protected body;
  function outer return integer is
    function inner return integer is begin return 1; end;
  begin
    return inner;
  end;
end package body;
entity e is end;
architecture a of e is
begin
  b : block is begin
    process
      procedure tick is begin end;
    begin
      wait;
    end process;
  end block;
  named : process begin wait; end process;
end;
"#,
    )]);
    let body = unit(&r, "PackageBody", "work.p");
    let bodies = all_bodies(&r);
    let find = |name: &str| {
        *bodies
            .iter()
            .find(|b| b.name == Some(Name::new(name)))
            .unwrap_or_else(|| panic!("no body {name}"))
    };
    // A protected method: enclosed by the unit, declared in the protected body.
    let inc = find("inc");
    assert_eq!(inc.scope.parent, None);
    let d = inc.scope.decl.unwrap();
    assert_eq!(body.tree.decl(d).name, Some(Name::new("inc")));
    let region = body.tree.region(inc.scope.region);
    assert!(
        matches!(region.owner, Owner::Decl(o) if body.tree.decl(o).name == Some(Name::new("counter")))
    );
    // A nested subprogram: enclosed by its parent body, declared in its locals.
    let outer = find("outer");
    let inner = find("inner");
    assert_eq!(inner.scope.parent, Some(outer.id));
    assert_eq!(
        outer.body.locals.decl(inner.scope.decl.unwrap()).name,
        Some(Name::new("inner"))
    );
    assert_eq!(inner.scope.region, ItemTree::ROOT);
    // An unlabelled process in a block: enclosed by the block's region.
    let arch = unit(&r, "Architecture", "work.e");
    let process = bodies
        .iter()
        .find(|b| b.name.is_none() && matches!(b.id, BodyId::Process(..)))
        .unwrap();
    assert_eq!(process.scope.decl, None);
    assert!(matches!(
        arch.tree.region(process.scope.region).owner,
        Owner::Block { .. }
    ));
    let tick = find("tick");
    assert_eq!(tick.scope.parent, Some(process.id));
    // A labelled process: declared by its label.
    let named = find("named");
    let label = arch.tree.decl(named.scope.decl.unwrap());
    assert_eq!(label.kind, DeclKind::Label(LabelClass::Process));
    assert_eq!(named.scope.region, ItemTree::ROOT);
}

#[test]
fn interface_lists_are_entered_at_their_entry_ordinal() {
    let r = report(&[(
        "p.vhd",
        "entity e is\n  generic (n : natural);\n  port (p : bit);\n  constant k : integer := 1;\nend;\n",
    )]);
    let t = &unit(&r, "Entity", "work.e").tree;
    let lists: Vec<_> = t
        .region(ItemTree::ROOT)
        .entries
        .iter()
        .filter_map(|e| match e.kind {
            EntryKind::Interface(r) => Some((r, e.ordinal)),
            _ => None,
        })
        .collect();
    assert_eq!(lists.len(), 2);
    for (region, ordinal) in lists {
        assert_eq!(t.interface_ordinal(region), Some(ordinal));
    }
    assert_eq!(t.interface_ordinal(ItemTree::ROOT), None);
}

#[test]
fn identifier_lists_share_the_ordinal_of_their_first_name() {
    let r = report(&[(
        "p.vhd",
        "package p is\n  constant z : integer := 0;\n  signal a, b, c : bit := '0';\nend;\n",
    )]);
    let t = &unit(&r, "Package", "work.p").tree;
    let first = decl(t, "a").ordinal;
    for name in ["a", "b", "c"] {
        let d = t
            .decls
            .iter()
            .position(|d| d.name == Some(Name::new(name)))
            .unwrap();
        assert_eq!(
            t.list_ordinal(downto::hir::DeclId(d as u32)),
            first,
            "{name}"
        );
    }
    let z = t
        .decls
        .iter()
        .position(|d| d.name == Some(Name::new("z")))
        .unwrap();
    assert_eq!(
        t.list_ordinal(downto::hir::DeclId(z as u32)),
        decl(t, "z").ordinal
    );
}

#[test]
fn guarded_blocks_declare_guard() {
    let r = report(&[(
        "e.vhd",
        "entity e is end;\narchitecture a of e is\n  signal clk : bit;\nbegin\n  b : block (clk = '1') is\n    generic (g : integer := 1);\n    alias x is guard;\n  begin\n  end block;\n  c : block is begin end block;\nend;\n",
    )]);
    let t = &unit(&r, "Architecture", "work.e").tree;
    let blocks: Vec<_> = t
        .regions
        .iter()
        .filter(|r| matches!(r.owner, Owner::Block { .. }))
        .collect();
    assert_eq!(blocks.len(), 2);
    let guards = |region: &downto::hir::Region| {
        region
            .entries
            .iter()
            .filter(|e| matches!(e.kind, EntryKind::Decl(d) if t.decl(d).kind == DeclKind::Guard))
            .count()
    };
    assert_eq!(guards(blocks[0]), 1);
    assert_eq!(guards(blocks[1]), 0);
    let g = decl(t, "guard");
    assert_eq!(g.kind, DeclKind::Guard);
    assert!(g.ordinal < decl(t, "x").ordinal);
}

#[test]
fn character_literals_are_overloadable_names() {
    let r = report(&[(
        "p.vhd",
        "package p is\n  type t is ('a', b);\n  constant c : t := 'a';\nend;\n",
    )]);
    let u = unit(&r, "Package", "work.p");
    let lit = u
        .exprs
        .exprs
        .iter()
        .find_map(|e| match e {
            Expr::Literal(l @ Literal::Char(_)) => Some(l.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(lit, Literal::Char('a'));
    // The designator is the name of the enumeration literal it may denote.
    assert_eq!(lit.designator(), decl(&u.tree, "'a'").name);
    assert_eq!(Literal::Integer(1).designator(), None);
}

#[test]
fn statement_labels_are_coarse_and_keyed_by_name() {
    let r = report(&[(
        "e.vhd",
        "entity e is end;\narchitecture a of e is\n  signal s : bit;\nbegin\n  l1 : s <= '1';\n  l2 : entity work.e;\n  l3 : process begin wait; end process;\nend;\n",
    )]);
    let t = &unit(&r, "Architecture", "work.e").tree;
    assert_eq!(decl(t, "l1").kind, DeclKind::Label(LabelClass::Statement));
    assert_eq!(decl(t, "l1").src, Src::Label);
    assert_eq!(decl(t, "l2").kind, DeclKind::Label(LabelClass::Statement));
    assert_eq!(decl(t, "l3").kind, DeclKind::Label(LabelClass::Process));
    assert!(matches!(decl(t, "l3").src, Src::Ast(_)));
}

/// Each name of an identifier list knows its position, so name resolution
/// can resolve copy k with names 1..k-1 visible and name k being declared
/// (LRM 6.4.2.1). Lists of one name are lists of one.
#[test]
fn identifier_lists_expose_each_names_position() {
    let r = report(&[(
        "p.vhd",
        "package p is\n  constant z : integer := 0;\n  signal a, b, c : bit := '0';\n  type r is record f, g : bit; end record;\nend;\n",
    )]);
    let t = &unit(&r, "Package", "work.p").tree;
    let id = |name: &str| {
        downto::hir::DeclId(
            t.decls
                .iter()
                .position(|d| d.name == Some(Name::new(name)))
                .unwrap() as u32,
        )
    };
    for (k, name) in ["a", "b", "c"].iter().enumerate() {
        let list = t.list(id(name));
        assert_eq!(list.first, id("a"), "{name}");
        assert_eq!(list.position, k as u32, "{name}");
        assert_eq!(list.len, 3, "{name}");
        // Copy k is resolved at its own ordinal, after names 1..k-1.
        assert_eq!(t.decl(id(name)).ordinal, t.decl(id("a")).ordinal + k as u32);
    }
    let z = t.list(id("z"));
    assert_eq!((z.first, z.position, z.len), (id("z"), 0, 1));
    let g = t.list(id("g"));
    assert_eq!((g.first, g.position, g.len), (id("f"), 1, 2));
    let r = t.list(id("r"));
    assert_eq!((r.position, r.len), (0, 1));
}
