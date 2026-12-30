//! How analysis work grows with the input, measured with the execution and
//! step counters of a session rather than with time. Each test builds one
//! shape at two sizes and checks that the work per declaration or per use
//! does not grow with the number of declarations.
use downto::api::Session;
use downto::syntax::GreenElement;
use downto::{Source, SourceId, SyntaxKind, parse};

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    s.count_steps();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

/// A package of `n` constants and signals, each with an alias and an
/// attribute specification, and an architecture that reads every alias
/// and attribute by expanded name.
fn attributes(n: usize) -> String {
    let mut src = String::from("package p is\n  attribute att : integer;\n");
    for i in 0..n {
        let class = if i % 2 == 0 { "constant" } else { "signal" };
        if i % 2 == 0 {
            src.push_str(&format!("  constant k{i} : integer := {i};\n"));
        } else {
            src.push_str(&format!("  signal k{i} : integer;\n"));
        }
        src.push_str(&format!("  alias a{i} : integer is k{i};\n"));
        src.push_str(&format!("  attribute att of k{i} : {class} is {i};\n"));
    }
    src.push_str(
        "end package;\nuse work.p.att;\nentity e is end entity;\n\
         architecture a of e is\n  signal x : integer;\nbegin\n",
    );
    for i in 0..n {
        src.push_str(&format!(
            "  x <= work.p.a{i} + work.p.k{i}'att + work.p.a{i}'att;\n"
        ));
    }
    src.push_str("end architecture;\n");
    src
}

/// An attribute name looks up the specifications of its own entity
/// instead of reading every specification of the region (LRM 7.2).
#[test]
fn an_attribute_name_examines_only_its_own_specifications() {
    let steps = |n: usize| {
        let src = attributes(n);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_steps();
        runs.get("attribute specification").copied().unwrap_or(0)
    };
    let (small, large) = (steps(10), steps(200));
    // One specification per attribute name of an object: `k'att`, and
    // `a'att`, whose attribute is that of the aliased object.
    assert_eq!(small, 10, "{small} specifications examined for 10 names");
    assert_eq!(large, 200, "{large} specifications examined for 200 names");
}

/// A package of `n` procedures whose bodies call the previous one.
fn chain(n: usize) -> String {
    let mut src = String::from("package p is\n");
    for i in 0..n {
        src.push_str(&format!("  procedure p{i}(x : inout integer);\n"));
    }
    src.push_str("end package;\npackage body p is\n");
    for i in 0..n {
        if i == 0 {
            src.push_str("  procedure p0(x : inout integer) is begin x := x + 1; end procedure;\n");
        } else {
            src.push_str(&format!(
                "  procedure p{i}(x : inout integer) is begin p{}(x); x := x + {i}; end procedure;\n",
                i - 1
            ));
        }
    }
    src.push_str("end package body;\n");
    src
}

/// A subprogram specification is paired with the bodies of its own name,
/// and a call looks for bodies without a specification among the bodies of
/// the called name only (LRM 4.10, 12.3).
#[test]
fn subprogram_bodies_are_found_by_name() {
    let steps = |n: usize| {
        let src = chain(n);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_steps();
        (
            runs.get("completion candidate").copied().unwrap_or(0),
            runs.get("body candidate").copied().unwrap_or(0),
        )
    };
    let ((pair_small, call_small), (pair_large, call_large)) = (steps(10), steps(200));
    // Each specification sees one body, its own, on each pass over the
    // package body.
    assert!(pair_small > 0, "no body examined for a specification");
    assert_eq!(
        pair_small / 10,
        pair_large / 200,
        "{pair_small} for 10, {pair_large} for 200"
    );
    assert_eq!((pair_small % 10, pair_large % 200), (0, 0));
    // Each of the n - 1 calls sees the bodies of the called name in the
    // regions around it, a number that does not depend on n.
    assert!(call_small > 0, "no body examined for a call");
    assert_eq!(
        call_small / 9,
        call_large / 199,
        "{call_small} bodies examined for 9 calls, {call_large} for 199"
    );
    assert_eq!(call_small % 9, 0);
    assert_eq!(call_large % 199, 0);
}

/// Overloads whose types share one simple name are told apart by their types,
/// which are found once each: no declaration is compared with every body.
#[test]
fn overloads_of_types_of_one_name_are_not_compared_pairwise() {
    for n in [10, 100] {
        let mut src = String::new();
        for i in 0..n {
            src.push_str(&format!("package p{i} is type t is (a{i}); end package;\n"));
        }
        src.push_str("package q is\n");
        for i in 0..n {
            src.push_str(&format!("  function f (x : work.p{i}.t) return integer;\n"));
        }
        src.push_str("end package;\npackage body q is\n");
        for i in (0..n).rev() {
            src.push_str(&format!(
                "  function f (x : work.p{i}.t) return integer is begin return {i}; end function;\n"
            ));
        }
        for i in 0..n {
            src.push_str(&format!("  constant c{i} : integer := f(work.p{i}.a{i});\n"));
        }
        src.push_str("end package body;\n");
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_steps();
        assert_eq!(runs.get("completion compared"), None, "{n} overloads");
    }
}

/// A generic package of 50 constants, `n` instances of it, and an
/// architecture that selects one constant from each instance.
fn instances(n: usize) -> String {
    let mut src = String::from("package g is\n  generic (k : integer);\n");
    for i in 0..50 {
        src.push_str(&format!("  constant c{i} : integer := k + {i};\n"));
    }
    src.push_str("end package;\n");
    for j in 0..n {
        src.push_str(&format!(
            "package i{j} is new work.g generic map (k => {j});\n"
        ));
    }
    src.push_str("entity e is end entity;\narchitecture a of e is\n  signal x : integer;\nbegin\n");
    for j in 0..n {
        src.push_str(&format!("  x <= work.i{j}.c{};\n", j % 50));
    }
    src.push_str("end architecture;\n");
    src
}

/// A name selected from a package instance is found in the exports of the
/// uninstantiated package, marked as seen through the instance: the
/// exports of each instance, a copy of all its declarations, are not
/// built (LRM 4.9).
#[test]
fn names_selected_from_instances_do_not_copy_the_package() {
    let runs = |n: usize| {
        let src = instances(n);
        let s = session(&[("g.vhd", "work", &src)]);
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let bind = s.resolve(false);
        let through = bind
            .units
            .iter()
            .flat_map(|u| &u.uses)
            .filter(|u| u.text.starts_with("work.i") && u.text.ends_with("@constant"))
            .count();
        assert_eq!(through, n, "uses seen through an instance");
        s.take_executions()
    };
    let (small, large) = (runs(10), runs(100));
    let count = |r: &downto::api::Executions, q: &str| r.get(q).copied().unwrap_or(0);
    assert_eq!(
        count(&small, "exports"),
        count(&large, "exports"),
        "exports built for 10 instances: {}, for 100: {}",
        count(&small, "exports"),
        count(&large, "exports")
    );
    // Whether the package is generic is decided once, not per selection.
    assert!(count(&small, "generic unit") > 0, "{small:?}");
    assert_eq!(count(&large, "generic unit"), count(&small, "generic unit"));
}

/// A node with many children finds the child containing a range by binary
/// search: only the children around the range are candidates, and the
/// child found is the one a scan of all children finds.
#[test]
fn a_wide_node_finds_its_child_by_search() {
    let mut src = String::from("package p is\n");
    for i in 0..500 {
        src.push_str(&format!("  constant c{i} : integer := {i};\n"));
    }
    src.push_str("end package;\n");
    let parsed = parse(Source {
        id: SourceId(0),
        text: &src,
    });
    let list = parsed
        .tree
        .descendants()
        .filter(|n| n.children().count() >= 500)
        .last()
        .expect("a node with a child per declaration");
    let base = list.text_range().start;
    let mut offset = base;
    let mut declarations = 0;
    for child in list.green().children() {
        let range = offset..offset + child.text_len();
        offset = range.end;
        let GreenElement::Node(green) = child else {
            continue;
        };
        if green.kind() != SyntaxKind::ConstantDeclaration {
            continue;
        }
        declarations += 1;
        let around = list
            .green()
            .children_around(range.start - base, range.end - base);
        assert!(around.len() <= 2, "{around:?} around {range:?}");
        let found = list.child_containing(&range).expect("the declaration");
        assert_eq!(found.text_range(), range);
        assert_eq!(found.kind(), SyntaxKind::ConstantDeclaration);
        // A range inside the declaration finds it too.
        let inner = range.start + 2..range.end - 1;
        assert_eq!(
            list.child_containing(&inner).map(|n| n.text_range()),
            Some(range)
        );
    }
    assert_eq!(declarations, 500);
}

/// A package of `n` constants, each one more than the one before, and an
/// architecture whose first choice adds a generic to the last constant and
/// whose other choices name each constant.
fn constant_chain(n: usize) -> String {
    let mut src = String::from("package p is\n  constant c0 : integer := 0;\n");
    for i in 1..n {
        src.push_str(&format!("  constant c{i} : integer := c{} + 1;\n", i - 1));
    }
    src.push_str(
        "end package;\nentity e is\n  generic (g : integer := 1);\nend entity;\n\
         architecture a of e is\nbegin\n  process\n    variable v : integer := 0;\n  begin\n",
    );
    src.push_str(&format!(
        "    case v is\n      when work.p.c{} + g => null;\n      when others => null;\n    end case;\n",
        n - 1
    ));
    src.push_str("    case v is\n");
    for i in 0..n {
        src.push_str(&format!("      when work.p.c{i} => null;\n"));
    }
    src.push_str("      when others => null;\n    end case;\n");
    src.push_str("    wait;\n  end process;\nend architecture;\n");
    src
}

/// The static class of a constant at the end of a chain is decided
/// however long the chain is, and each declaration is classified once
/// (LRM 9.4.2 b).
#[test]
fn a_chain_of_constants_is_classified_once_per_declaration() {
    let steps = |n: usize| {
        let src = constant_chain(n);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.exprs(false, &[]);
        let codes: Vec<&str> = report.types.diagnostics.iter().map(|d| d.1.code).collect();
        // Only the choice that adds the generic is not locally static.
        assert_eq!(codes, ["DT0386"], "{:?}", report.types.diagnostics);
        let runs = s.take_steps();
        (
            runs.get("static declaration").copied().unwrap_or(0),
            runs.get("static read").copied().unwrap_or(0),
        )
    };
    let ((decls_small, reads_small), (decls_large, reads_large)) = (steps(50), steps(1000));
    assert_eq!(
        decls_large - decls_small,
        950,
        "{decls_small} declarations classified for 50, {decls_large} for 1000"
    );
    // The declarations a classification reads are walked once each, not
    // again for each use.
    assert!(
        reads_large * 50 <= reads_small * 1000 * 2,
        "{reads_small} reads for 50 constants, {reads_large} for 1000"
    );
}

/// A package of `n` pure functions that each return a record of many
/// elements, none of an access type.
fn record_functions(n: usize) -> String {
    let mut src = String::from("package p is\n  type r is record\n");
    for i in 0..40 {
        src.push_str(&format!("    f{i} : integer;\n"));
    }
    src.push_str("  end record;\n");
    for j in 0..n {
        src.push_str(&format!("  function g{j} return r;\n"));
    }
    src.push_str("end package;\n");
    src
}

/// Whether a pure function returns a value with an access subelement (LRM
/// 4.2.1) is decided once per result type, without copying the type's
/// definition for each function.
#[test]
fn the_result_of_a_pure_function_is_checked_once_per_type() {
    let runs = |n: usize| {
        let src = record_functions(n);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        (s.take_executions(), s.take_steps())
    };
    let ((small, small_walk), (large, large_walk)) = (runs(10), runs(200));
    let walk = |r: &downto::api::Executions| r.get("access subelement walk").copied().unwrap_or(0);
    assert!(walk(&small_walk) > 0, "{small_walk:?}");
    assert_eq!(
        walk(&small_walk),
        walk(&large_walk),
        "types walked for 10 functions: {}, for 200: {}",
        walk(&small_walk),
        walk(&large_walk)
    );
    let count = |r: &downto::api::Executions| r.get("record_def_copy").copied().unwrap_or(0);
    assert_eq!(
        count(&small),
        count(&large),
        "record definitions copied for 10 functions: {}, for 200: {}",
        count(&small),
        count(&large)
    );
}

/// An architecture of `n` signals, each decorated through an alias when
/// `aliased`, and left without a specification otherwise, and a process
/// that reads the attribute of every signal by its own name.
fn decorated_through_aliases(n: usize, aliased: bool) -> String {
    let mut src = String::from(
        "entity e is end entity;\narchitecture a of e is\n  attribute lat : integer;\n",
    );
    for i in 0..n {
        src.push_str(&format!("  signal s{i} : bit;\n  alias e{i} is s{i};\n"));
        if aliased {
            src.push_str(&format!("  attribute lat of e{i} : signal is {i};\n"));
        }
    }
    src.push_str("begin\n  process\n    variable v : integer;\n  begin\n");
    for i in 0..n {
        src.push_str(&format!("    v := s{i}'lat;\n"));
    }
    src.push_str("    wait;\n  end process;\nend architecture;\n");
    src
}

/// The specifications that name an object through an alias are indexed by
/// the object once per declarative part: each designator is resolved once,
/// and a read of the attribute makes a fixed number of lookups, whether
/// the specification is found through an alias or not at all (LRM 7.2).
/// The counts are those the code notes: a path that resolved designators
/// per read without noting them would not show here.
#[test]
fn an_attribute_specified_through_an_alias_is_looked_up() {
    let steps = |n: usize, aliased: bool| {
        let src = decorated_through_aliases(n, aliased);
        let s = session(&[("e.vhd", "work", &src)]);
        let report = s.resolve(false);
        let undecorated = report
            .diagnostics
            .iter()
            .filter(|(_, d)| d.message.contains("no attribute specification gives"))
            .count();
        assert_eq!(
            report.diagnostics.len(),
            undecorated,
            "{:?}",
            report.diagnostics
        );
        assert_eq!(undecorated, if aliased { 0 } else { n });
        let runs = s.take_steps();
        let get = |k: &str| runs.get(k).copied().unwrap_or(0);
        (
            get("alias designator"),
            get("attribute specification lookup"),
            get("attribute specification"),
        )
    };
    for n in [10, 200] {
        // One designator per specification, resolved once; three lookups
        // per read, one of which finds the specification.
        assert_eq!(steps(n, true), (n, 3 * n, n), "{n} names through aliases");
        // Without specifications nothing is resolved and nothing found.
        assert_eq!(steps(n, false), (0, 3 * n, 0), "{n} undecorated names");
    }
}

/// A for generate statement of `n` blocks, each with a block configuration
/// of its own value, `n` block statements, each with a block configuration
/// of its own label, and `n` component instances, each with a component
/// configuration of its own label.
fn configured(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is end entity;\narchitecture a of leaf is begin end architecture;\n\
         entity top is end entity;\narchitecture rtl of top is\n  component leaf is end component;\nbegin\n",
    );
    src.push_str(&format!(
        "  g : for i in 0 to {} generate\n    u : leaf;\n  end generate;\n",
        n - 1
    ));
    for i in 0..n {
        src.push_str(&format!("  v{i} : leaf;\n"));
        src.push_str(&format!("  b{i} : block begin w : leaf; end block;\n"));
    }
    src.push_str("end architecture;\nconfiguration cfg of top is\n  for rtl\n");
    for i in 0..n {
        src.push_str(&format!(
            "    for g({i})\n      for u : leaf use entity work.leaf(a); end for;\n    end for;\n"
        ));
        src.push_str(&format!(
            "    for v{i} : leaf use entity work.leaf(a); end for;\n"
        ));
        src.push_str(&format!(
            "    for b{i}\n      for w : leaf use entity work.leaf(a); end for;\n    end for;\n"
        ));
    }
    src.push_str("  end for;\nend configuration;\n");
    src
}

/// The block configuration of a generated block or a block statement, and
/// the component configuration of an instance, are found by value and by
/// label, not by reading every configuration item of the block configuration (LRM 3.4.2,
/// 3.4.3).
#[test]
fn configuration_items_are_found_by_value_and_label() {
    let steps = |n: usize| {
        let src = configured(n);
        let s = session(&[("t.vhd", "work", &src)]);
        let report = s
            .elab(&downto::api::ElabRequest::new("work", "cfg"))
            .expect("root");
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        assert_eq!(report.metrics.instances, 3 * n + 1);
        let runs = s.take_steps();
        runs.get("configuration item").copied().unwrap_or(0)
    };
    let (small, large) = (steps(50), steps(1000));
    assert!(small > 0, "no configuration item counted");
    assert!(
        large * 50 <= small * 1000 * 2,
        "{small} configuration items examined for 50 blocks and instances, {large} for 1000"
    );
}

/// An architecture whose case choice is `INTEGER` followed by `k`
/// attributes `'BASE` and then `'HIGH`.
fn base_chain(k: usize) -> String {
    let mut src = String::from(
        "entity e is end entity;\narchitecture a of e is\nbegin\n  process\n    \
         variable v : integer := 0;\n  begin\n    case v is\n      when integer",
    );
    for _ in 0..k {
        src.push_str("'base");
    }
    src.push_str("'high => null;\n      when others => null;\n    end case;\n    wait;\n  end process;\nend architecture;\n");
    src
}

/// The subtype each attribute of a chain of `'BASE`, `'SUBTYPE` and
/// `'ELEMENT` denotes is classified once, not again for each attribute
/// whose prefix the chain is (LRM 9.4.2 f, 16.2.2).
#[test]
fn a_chain_of_subtype_attributes_is_classified_once_per_attribute() {
    let steps = |k: usize| {
        let src = base_chain(k);
        let s = session(&[("e.vhd", "work", &src)]);
        let report = s.statics();
        assert!(
            report.types.diagnostics.is_empty(),
            "{:?}",
            report.types.diagnostics
        );
        let runs = s.take_steps();
        runs.get("static attribute subtype").copied().unwrap_or(0)
    };
    let (small, large) = (steps(10), steps(200));
    assert!(small > 0, "no attribute subtype classified");
    assert!(
        large * 10 <= small * 200 * 2,
        "{small} attribute subtypes classified for 10 attributes, {large} for 200"
    );
}

/// A package of `n` constants, each naming the one before it, with a type
/// declared by an incomplete type declaration when `incomplete` is set.
fn chained_constants(n: usize, incomplete: bool) -> String {
    let mut src = String::from("package p is\n");
    if incomplete {
        src.push_str("  type t;\n  type t_ptr is access t;\n  type t is array (0 to 1) of bit;\n");
    }
    src.push_str("  constant c0 : integer := 0;\n");
    for i in 1..n {
        src.push_str(&format!("  constant c{i} : integer := c{};\n", i - 1));
    }
    if incomplete {
        src.push_str("  constant l : integer := t'length;\n");
    }
    src.push_str("end package;\n");
    src
}

/// The check of the names of incomplete types before their full
/// declaration (LRM 5.4.2) does no work in a unit without an incomplete
/// type declaration, and work linear in the names of one that has one.
#[test]
fn the_incomplete_type_check_is_linear_and_free_without_one() {
    let steps = |n: usize, incomplete: bool| {
        let src = chained_constants(n, incomplete);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.exprs(false, &[]);
        assert!(
            report.types.diagnostics.is_empty(),
            "{:?}",
            report.types.diagnostics
        );
        let runs = s.take_steps();
        runs.get("incomplete type check").copied().unwrap_or(0)
    };
    assert_eq!(steps(500, false), 0);
    let (small, large) = (steps(250, true), steps(1000, true));
    assert!(small > 0);
    // Four times the names may cost at most about four times the work; a
    // scan of the declarations per name costs sixteen times.
    assert!(large <= small * 5, "{small} steps for 250, {large} for 1000");
}

/// A package of `n` array types, each of two elements of the one before,
/// each with a constant, and `n` signals of the deepest type.
fn nested_objects(n: usize) -> String {
    let mut src =
        String::from("package p is\n  subtype t0 is bit_vector(0 to 1);\n  constant c0 : t0 := \"01\";\n");
    for i in 1..=n {
        src.push_str(&format!(
            "  type t{i} is array (0 to 1) of t{};\n  constant c{i} : t{i} := (others => c{});\n",
            i - 1,
            i - 1
        ));
    }
    for i in 0..n {
        src.push_str(&format!("  signal s{i} : t{n};\n"));
    }
    src.push_str("end package;\n");
    src
}

/// The element subtypes an object has are those of its declared subtype,
/// shared rather than copied for each object, so the work of classifying
/// objects of nested array types does not grow with the nesting depth
/// (LRM 5.3.2.2, 16.2.3).
#[test]
fn objects_share_the_element_subtypes_of_their_type() {
    let steps = |n: usize| {
        let src = nested_objects(n);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.statics();
        assert!(
            report.types.diagnostics.is_empty(),
            "{:?}",
            report.types.diagnostics
        );
        let runs = s.take_steps();
        runs.get("static element level").copied().unwrap_or(0)
    };
    let (small, large) = (steps(20), steps(160));
    assert!(small > 0, "no element level built");
    assert!(
        large * 20 <= small * 160 * 2,
        "{small} element levels built for 20 types and objects, {large} for 160"
    );
}

/// A package of `n` aliases, each of the one before, each read through
/// `'ELEMENT` by a constant; with `alternate`, every other alias is seen
/// with the subtype `uu(open)(open)` instead of `uu`.
fn alias_chain(n: usize, alternate: bool) -> String {
    let mut src = String::from(
        "package p is\n  type uu is array (natural range <>) of bit_vector;\n  \
         constant c : uu(0 to 1)(3 downto 0) := (others => x\"0\");\n  alias a0 : uu is c;\n",
    );
    for i in 1..n {
        src.push_str(&format!(
            "  alias a{i} : {} is a{};\n  constant k{i} : integer := a{i}'element'length;\n",
            if alternate && i % 2 == 1 {
                "uu(open)(open)"
            } else {
                "uu"
            },
            i - 1
        ));
    }
    src.push_str("end package;\n");
    src
}

/// An alias of an alias reads the element subtypes of the object at the
/// end of the chain in a fixed number of steps, whatever the length of the
/// chain (LRM 6.6.2).
#[test]
fn an_alias_of_an_alias_reads_its_element_subtypes_directly() {
    let steps = |n: usize, alternate: bool| {
        let src = alias_chain(n, alternate);
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.statics();
        assert!(
            report.types.diagnostics.is_empty(),
            "{:?}",
            report.types.diagnostics
        );
        let runs = s.take_steps();
        runs.get("static element level").copied().unwrap_or(0)
    };
    for alternate in [false, true] {
        let (small, large) = (steps(20, alternate), steps(320, alternate));
        assert!(small > 0, "no element level read");
        assert!(
            large * 20 <= small * 320 * 2,
            "{small} element levels built or read for 20 aliases, {large} for 320, alternating: {alternate}"
        );
    }
}

/// The query executions of binding a design, in total over every query.
fn bind_work(files: &[(&str, &str, &str)]) -> usize {
    let s = session(files);
    let report = s.resolve(false);
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
    s.take_executions().values().sum()
}

/// Binding work at sizes `n`, `2n` and `4n` grows linearly: the work the
/// last doubling adds is at most twice what the first added, with a little
/// slack for work that does not depend on the size.
fn assert_linear(what: &str, n: usize, work: impl Fn(usize) -> usize) {
    let (a, b, c) = (work(n), work(2 * n), work(4 * n));
    assert!(b > a && c > b, "{what}: no growth {a} {b} {c}");
    assert!(
        (c - b) * 20 <= (b - a) * 2 * 21,
        "{what}: {a}, {b}, {c} executions for {n}, {}, {} items",
        2 * n,
        4 * n
    );
}

/// A package of `n` constants, each read by name in an architecture.
fn many_declarations(n: usize) -> String {
    let mut src = String::from("package p is\n");
    for i in 0..n {
        src.push_str(&format!("  constant k{i} : integer := {i};\n"));
    }
    src.push_str(
        "end package;\nuse work.p.all;\nentity e is end entity;\n\
         architecture a of e is\n  signal x : integer;\nbegin\n",
    );
    for i in 0..n {
        src.push_str(&format!("  x <= k{i};\n"));
    }
    src.push_str("end architecture;\n");
    src
}

#[test]
fn binding_is_linear_in_the_number_of_declarations() {
    assert_linear("declarations", 100, |n| {
        bind_work(&[("p.vhd", "work", &many_declarations(n))])
    });
}

/// `n` nested blocks, each declaring a signal and reading the one of the
/// block around it and one of the architecture.
fn nested_blocks(n: usize) -> String {
    let mut src = String::from(
        "entity e is end entity;\narchitecture a of e is\n  signal s : integer;\nbegin\n",
    );
    for i in 0..n {
        let outer = if i == 0 { "s".to_owned() } else { format!("s{}", i - 1) };
        src.push_str(&format!(
            "b{i} : block\n  signal s{i} : integer;\nbegin\n  s{i} <= {outer} + s;\n"
        ));
    }
    for i in (0..n).rev() {
        src.push_str(&format!("end block b{i};\n"));
    }
    src.push_str("end architecture;\n");
    src
}

#[test]
fn binding_is_linear_in_the_depth_of_scopes() {
    assert_linear("depth", 10, |n| {
        bind_work(&[("e.vhd", "work", &nested_blocks(n))])
    });
}

/// `n` packages of one constant each, all used by one architecture that
/// reads every constant.
fn many_uses(n: usize) -> String {
    let mut src = String::new();
    for i in 0..n {
        src.push_str(&format!(
            "package p{i} is\n  constant k{i} : integer := {i};\nend package;\n"
        ));
    }
    for i in 0..n {
        src.push_str(&format!("use work.p{i}.all;\n"));
    }
    src.push_str("entity e is end entity;\narchitecture a of e is\n  signal x : integer;\nbegin\n");
    for i in 0..n {
        src.push_str(&format!("  x <= k{i};\n"));
    }
    src.push_str("end architecture;\n");
    src
}

#[test]
fn binding_is_linear_in_the_number_of_use_clauses() {
    assert_linear("uses", 20, |n| bind_work(&[("p.vhd", "work", &many_uses(n))]));
}

/// A package of `n` overloaded functions of one name, one per type, and
/// an architecture that calls each.
fn overloads(n: usize) -> String {
    let mut src = String::from("package p is\n");
    for i in 0..n {
        src.push_str(&format!(
            "  type t{i} is range 0 to {i};\n  function f(x : t{i}) return t{i};\n"
        ));
    }
    src.push_str("end package;\nuse work.p.all;\nentity e is end entity;\narchitecture a of e is\nbegin\n");
    for i in 0..n {
        src.push_str(&format!(
            "  process\n    variable v : t{i};\n  begin\n    v := f(v);\n    wait;\n  end process;\n"
        ));
    }
    src.push_str("end architecture;\n");
    src
}

/// Counts query executions only: every call of `f` sees all `n`
/// overloads, so the instructions of binding grow faster than this.
#[test]
fn binding_query_executions_are_linear_in_the_size_of_an_overload_set() {
    assert_linear("overloads", 20, |n| {
        bind_work(&[("p.vhd", "work", &overloads(n))])
    });
}

/// An architecture whose case choice and constant are each `head`
/// followed by `k` attributes `word` and then `'HIGH` or `'LENGTH`.
fn attribute_chain(head: &str, word: &str, k: usize) -> String {
    let chain = format!("'{word}").repeat(k);
    format!(
        "entity e is end entity;\narchitecture a of e is\n  \
         type u is array (natural range <>) of bit_vector;\n  \
         signal s : integer;\n  signal w : u(0 to 1)(0 to 3);\n  \
         subtype t is {head}{chain};\n  \
         constant c : integer := {head}{chain}'high;\nbegin\n  process\n    \
         variable v : integer := 0;\n  begin\n    case v is\n      \
         when {head}{chain}'high => null;\n      when others => null;\n    \
         end case;\n    wait;\n  end process;\nend architecture;\n"
    )
}

/// A chain of `'BASE`, `'SUBTYPE` or `'ELEMENT` attributes of any length,
/// legal or not, is typed, classified and evaluated on a small stack:
/// beyond the nesting limit of expressions typing defers it as `depth`
/// and reports nothing for it.
#[test]
fn long_attribute_chains_analyse_on_a_small_stack() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let deep = 20_000;
            for (head, word) in [
                ("s'subtype", "base"),
                ("s", "subtype"),
                ("w", "element"),
                ("integer", "base"),
            ] {
                let src = attribute_chain(head, word, deep);
                let s = session(&[("e.vhd", "work", &src)]);
                let exprs = downto::dump::exprs(&s.exprs(false, &[]), None);
                assert!(exprs.contains("deferred (depth)"), "{head} {word}");
                let statics = s.statics();
                assert!(
                    statics.types.diagnostics.is_empty(),
                    "{head} {word}: {:?}",
                    statics.types.diagnostics
                );
                let _ = s.eval(false);
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

/// An entity instance whose generic type actual is an index constraint of
/// `n` ranges on a scalar type, which the type stage reports.
fn wide_type_actual(n: usize) -> String {
    let ranges = vec!["0 to 1"; n].join(", ");
    format!(
        "entity leaf is generic (type t); end;\narchitecture a of leaf is begin end;\n\
         entity top is end;\narchitecture a of top is begin\n  \
         u : entity work.leaf generic map (t => integer({ranges}));\nend;\n"
    )
}

/// The issues of a generic type actual are kept to those within it by one
/// pass over its expressions, linear in their number and without a cap.
#[test]
fn the_expressions_of_a_generic_type_actual_are_visited_once() {
    let steps = |n: usize| {
        let src = wide_type_actual(n);
        let s = session(&[("t.vhd", "work", &src)]);
        let report = s.exprs(false, &[]);
        let codes: Vec<_> = report
            .types
            .diagnostics
            .iter()
            .map(|(_, d)| d.code)
            .collect();
        assert_eq!(codes, ["DT0309"], "{:?}", report.types.diagnostics);
        let runs = s.take_steps();
        runs.get("generic type actual tree").copied().unwrap_or(0)
    };
    let (small, large) = (steps(2000), steps(8000));
    // Every expression is visited: four times the ranges are at least
    // about four times the work, and at most about four times.
    assert!(large >= small * 3, "{small} steps for 2000, {large} for 8000");
    assert!(large <= small * 5, "{small} steps for 2000, {large} for 8000");
}

/// A package with left-deep chains of `n` operands: a sum of literals and
/// constants, a conjunction, a disjunction, a conjunction that a FALSE
/// operand cuts short before operands that would divide by zero, a
/// concatenation of strings and characters, and a function whose return
/// value is the sum; and an architecture with the sum.
fn operator_chains(n: usize) -> String {
    let join = |op: &str, f: &dyn Fn(usize) -> String| {
        (0..n).map(f).collect::<Vec<_>>().join(op)
    };
    let sum = join(" + ", &|i| if i % 2 == 0 { "1".into() } else { "one".into() });
    let all = join(" and ", &|_| "true".into());
    let any = join(" or ", &|i| if i + 1 == n { "true".into() } else { "false".into() });
    let cut = join(" and ", &|i| {
        if i == 0 { "false".into() } else { "(one / zero = 1)".into() }
    });
    let text = join(" & ", &|i| if i % 2 == 0 { "\"ab\"".into() } else { "'c'".into() });
    format!(
        "package p is\n  constant one : integer := 1;\n  constant zero : integer := 0;\n  \
         constant r : integer := {sum};\n  constant t : boolean := {all};\n  \
         constant o : boolean := {any};\n  constant f : boolean := {cut};\n  \
         constant s : string := {text};\n  constant sl : integer := s'length;\n  \
         function g return integer;\nend package;\n\
         package body p is\n  function g return integer is\n  begin\n    return {sum};\n  \
         end function;\n  constant gr : integer := g;\nend package body;\n\
         use work.p.all;\nentity top is end entity;\narchitecture a of top is\n  \
         constant r : integer := {sum};\nbegin\nend architecture;\n"
    )
}

/// Evaluate and elaborate [`operator_chains`] of `n` operands on a stack
/// of 2 MiB: every chain has its value and nothing is reported. Returns
/// the steps counted for the work that could grow faster than the chains.
fn chain_steps(n: usize) -> usize {
    let src = operator_chains(n);
    let s = session(&[("p.vhd", "work", &src)]);
    let report = s.eval(false);
    let diagnostics: Vec<String> = report
        .exprs
        .types
        .diagnostics
        .iter()
        .map(|(p, d)| format!("{p}:{:?}: {}: {}", d.span.range, d.code, d.message))
        .collect();
    assert!(diagnostics.is_empty(), "{n}: {diagnostics:?}");
    let text = downto::dump::eval(&report, Some(("work", "p")));
    let half = n / 2;
    let length = 2 * n.div_ceil(2) + half;
    for line in [
        format!("  constant work.p.r = {n}\n"),
        "  constant work.p.t = true\n".to_owned(),
        "  constant work.p.o = true\n".to_owned(),
        "  constant work.p.f = false\n".to_owned(),
        format!("  constant work.p.sl = {length}\n"),
        format!("  constant work.p(body).gr = {n}\n"),
    ] {
        assert!(text.contains(&line), "{n}: no {line:?} in\n{}", &text[..text.len().min(2000)]);
    }
    let elab = s
        .elab(&downto::api::ElabRequest::new("work", "top"))
        .expect("root");
    let text = downto::dump::elab(&elab);
    assert!(
        text.contains(&format!("\n  constant r : integer = {n}\n")),
        "{n}:\n{text}"
    );
    let steps = s.take_steps();
    ["typing conversion set", "eval concatenation element"]
        .iter()
        .map(|k| steps.get(*k).copied().unwrap_or(0))
        .sum()
}

/// Left-deep chains of binary operators of any length are typed and
/// evaluated with their values, on a small stack and in work linear in
/// their operands (issue 205). The full sizes run in the release scaling
/// run; smaller ones keep the check under debug assertions.
#[test]
fn long_operator_chains_have_their_values() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let (small, large) = if cfg!(debug_assertions) {
                (250, 1_000)
            } else {
                (25_000, 100_000)
            };
            let (a, b) = (chain_steps(small), chain_steps(large));
            assert!(a > 0, "no steps counted");
            assert!(b <= a * 5, "{a} steps for {small} operands, {b} for {large}");
        })
        .unwrap()
        .join()
        .unwrap();
}

/// A chain of `n` operands joined by `op`, alternating `a` and `b`.
fn alternating(n: usize, op: &str, a: &str, b: &str) -> String {
    (0..n)
        .map(|i| if i % 2 == 0 { a } else { b })
        .collect::<Vec<_>>()
        .join(&format!(" {op} "))
}

/// Packages with left-deep chains of `n` operands of declared operators:
/// a `"+"` of a user integer type, that `"+"` mixed with the predefined
/// `"-"` of the type, NUMERIC_STD `"+"` of UNSIGNED, in a constant and in
/// the return statement of a function, and NUMERIC_STD_UNSIGNED `"+"` of
/// STD_LOGIC_VECTOR; and a design entity that reads the user one.
fn declared_operator_chains(n: usize) -> String {
    let mixed = (1..n).fold(String::from("one"), |mut s, i| {
        s.push_str(if i % 3 == 0 { " - one" } else { " + one" });
        s
    });
    let sum = alternating(n, "+", "one", "one");
    let u = alternating(n, "+", "a", "1");
    let v = alternating(n, "+", "b", "1");
    format!(
        "package q is\n  type my_int is range 0 to 2000000000;\n  \
         function \"+\" (l, r : my_int) return my_int;\n  constant one : my_int := 1;\n\
         end package;\npackage body q is\n  function \"+\" (l, r : my_int) return my_int is\n  \
         begin\n    return my_int(integer(l) + integer(r));\n  end function;\nend package body;\n\
         library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std.all;\nuse work.q.all;\n\
         package p is\n  constant m : my_int := {sum};\n  constant x : my_int := {mixed};\n  \
         constant a : unsigned(31 downto 0) := x\"00000001\";\n  \
         constant u : unsigned(31 downto 0) := {u};\n  function g return unsigned;\nend package;\n\
         package body p is\n  function g return unsigned is\n  begin\n    return {u};\n  \
         end function;\n  constant gu : unsigned(31 downto 0) := g;\nend package body;\n\
         library ieee;\nuse ieee.std_logic_1164.all;\nuse ieee.numeric_std_unsigned.all;\n\
         package s is\n  constant b : std_logic_vector(31 downto 0) := x\"00000001\";\n  \
         constant v : std_logic_vector(31 downto 0) := {v};\nend package;\n\
         use work.q.all;\nentity top is end entity;\narchitecture a of top is\n  \
         constant r : my_int := work.p.m;\nbegin\nend architecture;\n"
    )
}

/// Evaluate and elaborate [`declared_operator_chains`] of `n` operands:
/// every chain has its value and nothing is reported. Returns the steps
/// counted.
fn declared_chain_steps(n: usize) -> usize {
    let s = session(&[("p.vhd", "work", &declared_operator_chains(n))]);
    let report = s.eval(false);
    assert!(
        report.exprs.types.diagnostics.is_empty(),
        "{n}: {:?}",
        report.exprs.types.diagnostics
    );
    let text = downto::dump::eval(&report, None);
    let mixed = (1..n).fold(1i64, |x, i| if i % 3 == 0 { x - 1 } else { x + 1 });
    let bits = format!("\"{n:032b}\" (31 downto 0)");
    for line in [
        format!("  constant work.p.m = {n}\n"),
        format!("  constant work.p.x = {mixed}\n"),
        format!("  constant work.p.u = {bits}\n"),
        format!("  constant work.p(body).gu = {bits}\n"),
        format!("  constant work.s.v = {bits}\n"),
    ] {
        assert!(text.contains(&line), "{n}: no {line:?} in\n{}", &text[..text.len().min(3000)]);
    }
    let elab = s
        .elab(&downto::api::ElabRequest::new("work", "top"))
        .expect("root");
    let text = downto::dump::elab(&elab);
    assert!(text.contains(&format!(" = {n}\n")), "{n}:\n{text}");
    s.take_steps().values().sum()
}

/// Left-deep chains of declared operators, user-defined and of the IEEE
/// packages, alone and mixed with predefined ones, are evaluated on a
/// small stack, in the direct evaluator and in a function body, in work
/// linear in their operands (issue 205): each call returns before the
/// next one starts.
#[test]
fn long_declared_operator_chains_have_their_values() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let (small, large) = if cfg!(debug_assertions) {
                (250, 1_000)
            } else {
                (25_000, 100_000)
            };
            let (a, b) = (declared_chain_steps(small), declared_chain_steps(large));
            assert!(a > 0, "no steps counted");
            assert!(b <= a * 5, "{a} steps for {small} operands, {b} for {large}");
        })
        .unwrap()
        .join()
        .unwrap();
}

/// Run `f` on a stack of 2 MiB.
fn on_a_small_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

/// The lengths of the chains of names the tests build.
const LINKS: (usize, usize) = if cfg!(debug_assertions) {
    (250, 1_000)
} else {
    (25_000, 100_000)
};

/// The steps `work` counts for the smaller and the larger of [`LINKS`]
/// grow no faster than the links.
fn assert_linear_in_links(what: &str, work: impl Fn(usize) -> usize) {
    let (small, large) = LINKS;
    let (a, b) = (work(small), work(large));
    assert!(a >= small, "{what}: only {a} steps counted for {small} links");
    assert!(
        b <= a * 5,
        "{what}: {a} steps for {small} links, {b} for {large}"
    );
}

/// `n` slices of the string `name`, which has the bounds 1 to 6.
fn slices(name: &str, n: usize) -> String {
    format!("{name}{}", "(1 to 6)".repeat(n))
}

/// A chain of slices, of `n` in all, whose value is a constant, the result
/// of a function and a constant of an architecture.
fn slice_chain(n: usize) -> String {
    format!(
        "package p is\n  constant c : string := \"abcdef\";\n  \
         constant r : string := {0};\n  function h return string;\nend package;\n\
         package body p is\n  function h return string is\n  begin\n    return {0};\n  end function;\n  \
         constant hr : string := h;\nend package body;\n\
         entity top is end entity;\narchitecture a of top is\n  \
         constant e : string := work.p.r;\nbegin\nend architecture;\n",
        slices("c", n)
    )
}

/// Chains of slices, which nest without parentheses, have their values on
/// a small stack in a constant, in a function body and in elaboration, in
/// work linear in their links (issue 217).
#[test]
fn postfix_chains_run_on_a_small_stack() {
    on_a_small_stack(|| {
        assert_linear_in_links("slices", |n| {
            let s = session(&[("p.vhd", "work", &slice_chain(n))]);
            let report = s.eval(false);
            assert!(report.exprs.types.diagnostics.is_empty());
            let text = downto::dump::eval(&report, None);
            for line in [
                "  constant work.p.r = \"abcdef\" (1 to 6)\n",
                "  constant work.p(body).hr = \"abcdef\" (1 to 6)\n",
            ] {
                assert!(text.contains(line), "no {line:?} in\n{text}");
            }
            let elab = s
                .elab(&downto::api::ElabRequest::new("work", "top"))
                .expect("root");
            let text = downto::dump::elab(&elab);
            assert!(text.contains("constant e : string(1 to 6) = \"abcdef\""), "{text}");
            // The interpreter, where each prefix is an operation of its own.
            let lowered = s.eval_lowered(false);
            assert!(lowered.compared > 1 && lowered.mismatches.is_empty());
            s.take_steps().values().sum()
        });
    });
}

/// Selected names, dereferences and indexed names, through access values
/// that designate their own object, are read and written on a small stack
/// in work linear in their links (issues 172 and 217).
#[test]
fn chains_through_access_values_have_their_values() {
    let list = |target: String, value: String| {
        format!(
            "package p is\n  type node;\n  type ptr is access node;\n  \
             type node is record\n    v : integer;\n    nxt : ptr;\n  end record;\n  \
             type cell;\n  type cptr is access cell;\n  type cell is array (0 to 1) of cptr;\n  \
             function f return integer;\n  function g return boolean;\nend package;\n\
             package body p is\n  function f return integer is\n    \
             variable p : ptr := new node'(1, null);\n  begin\n    p.nxt := p;\n    \
             {target} := 5;\n    return {value};\n  end function;\n"
        )
    };
    let shape = move |kind: &str, n: usize| {
        let head = match kind {
            "selected" => {
                let x = format!("p{}.v", ".nxt".repeat(n));
                list(x.clone(), x)
            }
            "dereferenced" => {
                let x = format!("p{}.v", ".all.nxt".repeat(n / 2));
                list(x.clone(), x)
            }
            _ => list("p.v".into(), "p.v".into()),
        };
        let index = if kind == "indexed" { n } else { 1 };
        format!(
            "{head}  function g return boolean is\n    variable p : cptr := new cell'(null, null);\n  \
             begin\n    p(1) := p;\n    p{0} := p;\n    return p{0} = p;\n  end function;\n  \
             constant r : integer := f;\n  constant q : boolean := g;\nend package body;\n",
            "(1)".repeat(index)
        )
    };
    on_a_small_stack(move || {
        for kind in ["selected", "dereferenced", "indexed"] {
            assert_linear_in_links(kind, |n| {
                let s = session(&[("p.vhd", "work", &shape(kind, n))]);
                let report = s.eval(false);
                assert!(report.exprs.types.diagnostics.is_empty());
                let text = downto::dump::eval(&report, None);
                for line in ["(body).r = 5\n", "(body).q = true\n"] {
                    assert!(text.contains(line), "{kind}: no {line:?} in\n{text}");
                }
                s.take_steps().values().sum()
            });
        }
    });
}

/// A chain of slices works wherever a name of an object stands: as an
/// alias, the prefix of attributes, the target of assignments, an actual, a
/// formal, a member of a sensitivity list and a case selector (issue 217).
#[test]
fn long_names_of_objects_work_in_every_place() {
    let source = |n: usize| {
        let x = |name: &str| slices(name, n);
        format!(
            "entity sub is\n  port (i : in string(1 to 6); o : out string(1 to 6));\nend entity;\n\
             architecture a of sub is\nbegin\n  o <= i;\nend architecture;\n\
             entity top is end entity;\narchitecture a of top is\n  \
             signal s, t, u, w : string(1 to 6);\n  signal e : boolean;\n  alias al is {s};\n  \
             function f return integer is\n    variable a : string(1 to 6);\n  begin\n    \
             {a} := \"ghijkl\";\n    case {a} is\n      \
             when \"ghijkl\" => return 6;\n      when others => return 0;\n    end case;\n  \
             end function;\n  constant r : integer := f;\nbegin\n  \
             x : entity work.sub port map ({i} => {s}, {o} => t);\n  \
             e <= {s}'event and {s}'length = 6;\n  \
             process ({t}) begin\n    {u} <= al;\n  end process;\n  \
             process (all) begin\n    {w} <= {t};\n  end process;\nend architecture;\n",
            a = x("a"),
            i = x("i"),
            o = x("o"),
            s = x("s"),
            t = x("t"),
            u = x("u"),
            w = x("w"),
        )
    };
    on_a_small_stack(move || {
        assert_linear_in_links("places", |n| {
            let s = session(&[("top.vhd", "work", &source(n))]);
            let report = s.eval(false);
            let found = &report.exprs.types.diagnostics;
            assert!(found.is_empty(), "{:?}", found.iter().map(|(_, d)| d.code).collect::<Vec<_>>());
            s.statics();
            let elab = s
                .elab(&downto::api::ElabRequest::new("work", "top"))
                .expect("root");
            let text = downto::dump::elab(&elab);
            for line in [
                "constant r : integer = 6",
                "sensitivity t\n    drives u",
                "sensitivity all: t\n    drives w",
            ] {
                assert!(text.contains(line), "no {line:?} in\n{text}");
            }
            assert!(elab.diagnostics.is_empty(), "{:?}", elab.diagnostics.len());
            s.take_steps().values().sum()
        });
    });
}

/// The signals a process is sensitive to are found in work linear in the
/// links of the names it reads, whatever is at the root of a name: a
/// signal, another object, a function call or an attribute (LRM 10.2, 11.3,
/// 11.6).
#[test]
fn sensitivity_is_linear_in_the_links_of_a_name() {
    let source = |root: &str, n: usize| {
        let x = slices(root, n);
        format!(
            "package t is\n  constant c : string(1 to 6) := \"abcdef\";\n  \
             function f(k : integer) return string;\nend package;\n\
             package body t is\n  function f(k : integer) return string is\n  begin\n    \
             return c;\n  end function;\nend package body;\n\
             use work.t.all;\nentity top is\n  generic (g : string(1 to 6) := \"abcdef\");\n\
             end entity;\narchitecture a of top is\n  \
             signal s, s1, s2, s3 : string(1 to 6);\n  signal b : boolean;\n  signal k : integer;\n  \
             alias cl is c;\n  \
             procedure p(signal v : in string) is\n  begin\n  end procedure;\nbegin\n  \
             s1 <= {x};\n  \
             with {x} select s2 <= {x} when \"abcdef\", s when others;\n  \
             assert {x} = s;\n  \
             process (all) begin\n    s3 <= {x};\n    s3 <= force {x};\n    \
             case {x} is\n      when others => null;\n    end case;\n  end process;\n\
             end architecture;\n"
        )
    };
    // The name at the root and the signals read through it.
    for (root, signals) in [
        ("c", ""),
        ("cl", ""),
        ("g", ""),
        ("f(k)", "k"),
        ("s", "s"),
        ("s'delayed(1 ns)", "s'delayed"),
    ] {
        on_a_small_stack(move || {
            assert_linear_in_links(root, |n| {
                let s = session(&[("top.vhd", "work", &source(root, n))]);
                let elab = s
                    .elab(&downto::api::ElabRequest::new("work", "top"))
                    .expect("root");
                let text = downto::dump::elab(&elab);
                let line = format!("sensitivity all: {signals}\n");
                assert!(text.contains(&line), "no {line:?} in\n{text}");
                assert!(elab.diagnostics.is_empty(), "{}", elab.diagnostics.len());
                s.take_steps().values().sum()
            });
        });
    }
}

/// So are those of a name that selects elements of nested records.
#[test]
fn sensitivity_is_linear_in_the_selected_elements_of_a_name() {
    assert_linear("nested records", 100, |n| {
        let types: String = (1..=n)
            .map(|i| format!("  type r{i} is record\n    e : r{};\n  end record;\n", i - 1))
            .collect();
        let source = format!(
            "entity top is end entity;\narchitecture a of top is\n  subtype r0 is bit;\n{types}  \
             signal y : bit;\nbegin\n  process (all)\n    variable v : r{n};\n  begin\n    \
             y <= v{};\n  end process;\nend architecture;\n",
            ".e".repeat(n)
        );
        let s = session(&[("top.vhd", "work", &source)]);
        let elab = s
            .elab(&downto::api::ElabRequest::new("work", "top"))
            .expect("root");
        assert!(elab.diagnostics.is_empty(), "{}", elab.diagnostics.len());
        let steps = s.take_steps();
        steps["signal root"] + steps["sensitivity rule"]
    });
}

/// The name of the implicit signal `n` signal attributes and the elements
/// and slices between them give, from the signal `s` of type string(1 to 6);
/// what the elaboration dump prints for it.
fn nested_signals(n: usize) -> (String, String) {
    let links = [
        ("'delayed", "'delayed"),
        ("'delayed(1 ns)", "'delayed"),
        ("(2 to 5)'delayed(1 ns)", "(2 to 5)'delayed"),
        ("(3 to 4)'delayed'delayed(1 ns)", "(3 to 4)'delayed'delayed"),
    ];
    let mut name = String::from("s");
    let mut shown = String::from("s");
    for (i, (x, y)) in links.iter().enumerate() {
        let k = if i < 2 { n / 2 } else { 1 };
        name += &x.repeat(k);
        shown += &y.repeat(k);
    }
    (name, shown)
}

/// The attributes of implicit signals nest without parentheses (LRM 8.1,
/// 16.2.4): such a name of any length is typed, classified, evaluated and
/// elaborated on a small stack in work linear in its attributes, as a value,
/// as the prefix of any other attribute, in a sensitivity list and in the
/// sets of `all` and of the concurrent statements (issues 238 and 239).
#[test]
fn nested_signal_attributes_run_on_a_small_stack() {
    on_a_small_stack(|| {
        assert_linear_in_links("nested signal attributes", |n| {
            let (name, shown) = nested_signals(n);
            let source = format!(
                "entity top is end entity;\narchitecture a of top is\n  \
                 signal s : string(1 to 6);\n  signal t : string(1 to 2);\n  \
                 signal u : character;\n  signal b, c, d : boolean;\n  signal v : integer;\nbegin\n  \
                 c1 : t <= {name};\n  c2 : u <= {name}(3);\n  \
                 c3 : b <= {name}'stable(1 ns)'quiet'delayed;\n  \
                 c4 : c <= {name}'event and {name}'last_value = \"ab\";\n  \
                 c5 : v <= {name}'length;\n  c6 : assert {name}'transaction = '0';\n  \
                 c7 : process ({name}) begin end process;\n  \
                 c8 : process (all) begin\n    for i in {name}'range loop\n      \
                 d <= {name}(i) = 'a';\n    end loop;\n  end process;\nend architecture;\n"
            );
            let s = session(&[("top.vhd", "work", &source)]);
            let exprs = downto::dump::exprs(&s.exprs(false, &[]), None);
            assert!(!exprs.contains("deferred"), "a name is deferred");
            let statics = s.statics();
            assert!(statics.types.diagnostics.is_empty());
            let report = s.eval(false);
            assert!(report.exprs.types.diagnostics.is_empty());
            let elab = s
                .elab(&downto::api::ElabRequest::new("work", "top"))
                .expect("root");
            assert!(elab.diagnostics.is_empty(), "{}", elab.diagnostics.len());
            let text = downto::dump::elab(&elab);
            for (head, tail) in [
                ("c1: assignment\n    sensitivity ", ""),
                ("c2: assignment\n    sensitivity ", "(3)"),
                ("c3: assignment\n    sensitivity ", "'stable'quiet'delayed"),
                ("c4: assignment\n    sensitivity ", ""),
                ("c5: assignment\n    sensitivity ", ""),
                ("c6: assertion\n    sensitivity ", "'transaction"),
                ("c7: process\n    sensitivity ", ""),
                ("c8: process\n    sensitivity all: ", ""),
            ] {
                let line = format!("  {head}{shown}{tail}\n");
                assert!(text.contains(&line), "no line {head}...{tail}");
            }
            s.take_steps().values().sum()
        });
    });
}

/// A name with an index at each of its links gives the signals of every
/// index expression (LRM 10.2) in work linear in the links, for a signal,
/// a formal signal parameter and another object.
#[test]
fn sensitivity_is_linear_in_the_index_expressions_of_a_name() {
    assert_linear("indices", 60, |n| {
        let types: String = (1..=n)
            .map(|i| format!("  type t{i} is array (0 to 1) of t{};\n", i - 1))
            .collect();
        let signals: String = (1..=n)
            .map(|i| format!("  signal i{i} : integer range 0 to 1;\n"))
            .collect();
        let name: String = (1..=n).map(|i| format!("(i{i})")).collect();
        let all: String = (1..=n).map(|i| format!(", i{i}")).collect();
        let source = format!(
            "entity top is end entity;\narchitecture a of top is\n  subtype t0 is bit;\n{types}{signals}  \
             signal y : bit;\n  signal w : t{n};\nbegin\n  process (all)\n    variable v : t{n};\n  begin\n    \
             y <= v{name};\n  end process;\n  process (all)\n    \
             procedure p(signal q : in t{n}) is\n      variable b : bit;\n    begin\n      \
             b := q{name};\n    end procedure;\n  begin\n    p(w);\n  end process;\nend architecture;\n",
        );
        let s = session(&[("top.vhd", "work", &source)]);
        let elab = s
            .elab(&downto::api::ElabRequest::new("work", "top"))
            .expect("root");
        assert!(elab.diagnostics.is_empty(), "{}", elab.diagnostics.len());
        let text = downto::dump::elab(&elab);
        // The second set begins with the actual.
        for line in [format!("all: {}\n", &all[2..]), format!("{all}\n")] {
            assert_eq!(text.matches(&line).count(), 1, "{text}");
        }
        let steps = s.take_steps();
        steps["signal root"] + steps["sensitivity rule"]
    });
}

/// The signals that called subprograms read are found in work linear in the
/// calls (LRM 4.3, 11.3): along a chain of calls, where one process calls
/// many subprograms that all call one, and where many processes call the
/// first of a chain.
#[test]
fn sensitivity_is_linear_in_the_calls() {
    let read = |name: String, value: String| {
        format!("  impure function {name} return bit is begin return {value}; end function;\n")
    };
    let process = |statements: String| {
        format!("  process (all)\n    variable v : bit;\n  begin\n{statements}  end process;\n")
    };
    for (kind, set) in [("chain", "s1, s0"), ("fan", "s0"), ("processes", "s0")] {
        assert_linear(kind, 500, |n| {
            let mut declarations = read("f0".to_owned(), "s0".to_owned());
            for i in 1..n {
                let value = match kind {
                    "chain" if i == 1 => "s1 or f0".to_owned(),
                    "fan" => "f0".to_owned(),
                    _ => format!("f{}", i - 1),
                };
                declarations += &read(format!("f{i}"), value);
            }
            let last = format!("    v := f{};\n", n - 1);
            let statements = match kind {
                "chain" => process(last),
                "fan" => process((0..n).map(|i| format!("    v := f{i};\n")).collect()),
                _ => (0..n).map(|_| process(last.clone())).collect(),
            };
            let source = format!(
                "entity top is end entity;\narchitecture a of top is\n  signal s0, s1 : bit;\n\
                 {declarations}begin\n{statements}end architecture;\n"
            );
            let s = session(&[("top.vhd", "work", &source)]);
            let elab = s
                .elab(&downto::api::ElabRequest::new("work", "top"))
                .expect("root");
            assert!(elab.diagnostics.is_empty(), "{}", elab.diagnostics.len());
            let text = downto::dump::elab(&elab);
            let processes = if kind == "processes" { n } else { 1 };
            assert_eq!(text.matches(&format!("all: {set}\n")).count(), processes);
            let steps = s.take_steps();
            assert!(steps["sensitivity of calls"] >= n);
            steps["sensitivity of calls"] + steps["signal root"] + steps["process shape"]
        });
    }
}

/// What the names in called subprograms go by is found in work linear in the
/// calls and in the declarations (LRM 8.1, 9.4.2, 4.9): the constants and
/// aliases of many subprograms, those of one that many processes call, the
/// subprograms of one package instance and those of many, with constants that
/// the generics decide, and the subtypes of one, each formed with the last.
#[test]
fn sensitivity_is_linear_in_the_declarations_of_the_called() {
    for (kind, set) in [
        ("locals", "s(3)"),
        ("processes", "s(3)"),
        ("instance", "own(3)"),
        ("instances", "own(3)"),
        ("instances with constants", "own(3)"),
        ("subtypes", "s"),
    ] {
        assert_linear(kind, 100, |n| {
            let local = |i: usize| {
                format!(
                    "    constant k{i} : natural := 3;\n    \
                     alias w{i} : bit_vector(0 to 7) is s;\n"
                )
            };
            let function = |i: usize, declarations: &str, value: &str| {
                format!(
                    "  impure function f{i} return bit is\n{declarations}  \
                     begin\n    return {value};\n  end function;\n"
                )
            };
            let packages = |functions: usize, declarations: &str, value: &str| {
                let head = |i| format!("  impure function f{i} return bit;\n");
                let heads: String = (0..functions).map(head).collect();
                let bodies: String = (0..functions)
                    .map(|i| function(i, declarations, value))
                    .collect();
                format!(
                    "package gp is\n  generic (g : natural);\n  \
                     signal own : bit_vector(0 to 7);\n{heads}end package;\n\
                     package body gp is\n{bodies}end package body;\n"
                )
            };
            let instance =
                |i: usize| format!("  package p{i} is new work.gp generic map (g => 3);\n");
            let (library, declarations, calls): (String, String, Vec<String>) = match kind {
                "locals" => (
                    String::new(),
                    (0..n)
                        .map(|i| function(i, &local(i), &format!("w{i}(k{i})")))
                        .collect(),
                    (0..n).map(|i| format!("f{i}")).collect(),
                ),
                "processes" => (
                    String::new(),
                    function(0, &(0..n).map(local).collect::<String>(), "w0(k0)"),
                    vec!["f0".to_owned(); n],
                ),
                "instance" => (
                    packages(n, "", "own(g)"),
                    instance(0),
                    (0..n).map(|i| format!("p0.f{i}")).collect(),
                ),
                "subtypes" => {
                    let next = |i: usize| format!("    subtype r{} is r{i};\n", i + 1);
                    let first = "    constant k : natural := 2;\n    \
                                 subtype r0 is natural range 1 to k + g;\n";
                    let chain: String = (0..n).map(next).collect();
                    let reads: String = (0..n).map(|i| format!("    v := s(r{i})(1);\n")).collect();
                    let body = format!(
                        "  impure function f0 return bit is\n{first}{chain}    \
                         variable v : bit;\n  begin\n{reads}    return v;\n  end function;\n"
                    );
                    (String::new(), body, vec!["f0".to_owned()])
                }
                "instances with constants" => (
                    packages(1, "    constant k : natural := g;\n", "own(k)"),
                    (0..n).map(instance).collect(),
                    (0..n).map(|i| format!("p{i}.f0")).collect(),
                ),
                _ => (
                    packages(1, "", "own(g)"),
                    (0..n).map(instance).collect(),
                    (0..n).map(|i| format!("p{i}.f0")).collect(),
                ),
            };
            let process = |calls: &[String]| {
                let calls: String = calls.iter().map(|c| format!("    v := {c};\n")).collect();
                format!("  process (all)\n    variable v : bit;\n  begin\n{calls}  end process;\n")
            };
            let statements: String = match kind {
                "processes" => calls.chunks(1).map(process).collect(),
                _ => process(&calls),
            };
            let source = format!(
                "{library}entity top is generic (g : natural := 1); end entity;\n\
                 architecture a of top is\n  signal s : bit_vector(0 to 7);\n{declarations}begin\n{statements}\
                 end architecture;\n"
            );
            let s = session(&[("top.vhd", "work", &source)]);
            let request = downto::api::ElabRequest::new("work", "top");
            let elab = s.elab(&request).expect("root");
            assert!(elab.diagnostics.is_empty(), "{:?}", elab.diagnostics);
            let text = downto::dump::elab(&elab);
            let processes = if kind == "processes" { n } else { 1 };
            assert_eq!(text.matches(&format!("all: {set}\n")).count(), processes);
            let steps = s.take_steps();
            let counted = [
                "sensitivity of calls",
                "static name",
                "static class",
                "elab body of a set",
            ];
            // One that no name needs is not counted at all.
            let work: usize = counted.iter().filter_map(|k| steps.get(k)).sum();
            assert!(work > 0);
            work
        });
    }
}

/// What the subprograms that processes with `all` call lead to is found once
/// for all processes (LRM 11.3), whichever of them each calls and however
/// many, and whether it is an error, is in the unit of the process or is of
/// its entity.
#[test]
fn parents_of_signal_readers_are_found_in_linear_work() {
    for (kind, calls, value, errors) in [
        ("library", 1, "'1'", 0),
        ("library", 8, "'1'", 0),
        ("library", 9, "'1'", 0),
        ("library", 1, "s", 1),
        ("units", 1, "'1'", 0),
        ("architecture", 1, "s", 0),
        ("entity", 1, "s", 0),
    ] {
        assert_linear(&format!("{kind} {calls} {value}"), 40, |n| {
            let (mut heads, mut bodies) = (String::new(), String::new());
            for i in 0..n {
                let value = match i {
                    0 => value.to_owned(),
                    1 => "f0".to_owned(),
                    _ => format!("f{} or f{}", i - 1, i / 2),
                };
                let head = format!("  impure function f{i} return bit");
                heads += &format!("{head};\n");
                bodies += &format!("{head} is begin return {value}; end function;\n");
            }
            let of = if matches!(kind, "library" | "units") {
                "work.lib."
            } else {
                ""
            };
            let process = |i: usize| {
                let calls: String = (0..calls)
                    .map(|c| format!("    v := {of}f{};\n", (i + n - c) % n))
                    .collect();
                format!(
                    "  process (all)\n    variable v : bit;\n  begin\n{calls}  end process;\n"
                )
            };
            let signal = "  signal s : bit;\n";
            let library = format!(
                "package lib is\n{signal}{heads}end package;\n\
                 package body lib is\n{bodies}end package body;\n"
            );
            let top = |name: &str, entity: &str, own: &str, processes: &str| {
                format!(
                    "entity {name} is\n{entity}end entity;\n\
                     architecture a of {name} is\n{own}begin\n{processes}end architecture;\n"
                )
            };
            let all: String = (0..n).map(process).collect();
            let own = format!("{signal}{bodies}");
            let source = match kind {
                "library" => library + &top("top", "", "", &all),
                "units" => {
                    let one = |i| top(&format!("top{i}"), "", "", &process(i));
                    library + &(0..n).map(one).collect::<String>()
                }
                "architecture" => top("top", "", &own, &all),
                _ => top("top", &own, "", &all),
            };
            let s = session(&[("top.vhd", "work", &source)]);
            let found = s.eval(false).exprs.types.diagnostics.len();
            assert_eq!(found, errors * n);
            let steps = s.take_steps();
            let of = |name: &str| steps.get(name).copied().unwrap_or_default();
            of("signal readers") + of("sensitivity of calls")
        });
    }
}

/// A name whose root has several interpretations keeps them through its
/// links when each gives a type of its own. Each link asks whether the
/// expression is one typing leaves undecided (decision 0016), which is
/// looked up once for each prefix, not once for each link of each name.
#[test]
fn ambiguous_long_names_are_typed_in_linear_work() {
    for (kind, link) in [
        ("selected", ".nxt"),
        ("dereferenced", ".all.nxt"),
        ("indexed", ".arr(1)"),
    ] {
        on_a_small_stack(move || {
            assert_linear_in_links(kind, |n| {
                let types: String = (1..=2)
                    .map(|i| {
                        format!(
                            "  type r{i};\n  type a{i} is access r{i};\n  \
                             type v{i} is array (0 to 1) of a{i};\n  \
                             type r{i} is record\n    nxt : a{i};\n    arr : v{i};\n    \
                             s : integer;\n  end record;\n"
                        )
                    })
                    .collect();
                let name = format!("h{}.s", link.repeat(n));
                let source = format!(
                    "package p is\nend package;\npackage body p is\n{types}  \
                     procedure q is\n    \
                     impure function h return a1 is begin return null; end function;\n    \
                     impure function h return a2 is begin return null; end function;\n    \
                     variable c : integer;\n  begin\n    c := {name};\n  end procedure;\n\
                     end package body;\n"
                );
                let s = session(&[("p.vhd", "work", &source)]);
                let report = s.types(false, &[]);
                let codes: Vec<&str> = report.diagnostics.iter().map(|(_, d)| d.code).collect();
                assert_eq!(codes, ["DT0305"], "{kind}");
                let steps = s.take_steps();
                assert!(steps["typing disputed family"] >= n);
                steps.values().sum()
            });
        });
    }
}

/// An attribute name whose prefix is illegal is typed and reported once, on
/// a small stack, however many attributes follow (LRM 16.2.4).
#[test]
fn nested_attributes_of_an_illegal_prefix_are_reported_once() {
    on_a_small_stack(|| {
        assert_linear_in_links("illegal prefixes", |n| {
            let source = format!(
                "entity e is end entity;\narchitecture a of e is\n  constant k : bit := '0';\n  \
                 signal b : boolean;\nbegin\n  b <= k{}'event;\nend architecture;\n",
                "'delayed(1 ns)".repeat(n)
            );
            let s = session(&[("e.vhd", "work", &source)]);
            let report = s.types(false, &[]);
            let codes: Vec<&str> = report.diagnostics.iter().map(|(_, d)| d.code).collect();
            assert_eq!(codes, ["DT0330"]);
            s.take_steps().values().sum()
        });
    });
}

/// A chain of names in an illegal expression is typed and reported once, on
/// a small stack.
#[test]
fn a_long_name_in_an_error_is_reported_once() {
    on_a_small_stack(|| {
        assert_linear_in_links("errors", |n| {
            let c = slices("c", n);
            let src = format!(
                "package p is\n  constant c : string(1 to 6) := \"abcdef\";\n  \
                 constant a : integer := {c};\n  constant b : string := {c}.foo;\n  \
                 constant d : character := {c}(1)(2);\n  constant e : string := {};\nend package;\n",
                slices("nope", n)
            );
            let s = session(&[("p.vhd", "work", &src)]);
            let report = s.types(false, &[]);
            let codes: Vec<&str> = report.diagnostics.iter().map(|(_, d)| d.code).collect();
            assert_eq!(codes, ["DT0302", "DT0316", "DT0315", "DT0206"]);
            s.take_steps().values().sum()
        });
    });
}

/// The lines of the expressions of a chain hold a bounded part of the text
/// of the ones nested deeply, so the reports of expressions and of static
/// classes grow with the chain and not with its square.
#[test]
fn the_report_of_a_chain_grows_with_its_length() {
    on_a_small_stack(|| {
        let size = |n: usize, classes: bool| {
            let s = session(&[("p.vhd", "work", &slice_chain(n))]);
            let report = if classes { s.statics() } else { s.exprs(false, &[]) };
            let lines = report.units.iter().flat_map(|u| &u.lines);
            lines.map(String::len).sum::<usize>()
        };
        for classes in [false, true] {
            assert_linear_in_links("report", |n| size(n, classes));
        }
    });
}

/// A long name or operator chain has the static class of a short one: a
/// chain of slices of a locally static constant is locally static and one of
/// a globally static constant is globally static (LRM 9.4.2, 9.4.3).
#[test]
fn long_chains_have_the_static_class_of_short_ones() {
    let classes = |n: usize| {
        let src = format!(
            "package p is\n  constant c : string(1 to 6) := \"abcdef\";\n  constant g : string(1 to 6);\n  \
             constant r : string := {};\n  constant q : string := {};\n  \
             constant l : integer := {}'length;\n  constant o : integer := 1{};\nend package;\n\
             use work.p.all;\nentity e is end entity;\narchitecture a of e is\nbegin\n  \
             process\n    variable v : string(1 to 6);\n  begin\n    case v is\n      \
             when {} => null;\n      when {} => null;\n      \
             when others => null;\n    end case;\n    wait;\n  end process;\n\
             end architecture;\n",
            slices("c", n),
            slices("g", n),
            slices("g", n),
            " + 1".repeat(n),
            slices("c", n),
            slices("g", n),
        );
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.statics();
        // A choice is locally static (LRM 10.9): that of `c`, not of `g`.
        let choices: Vec<_> = (report.types.diagnostics.iter())
            .filter(|(_, d)| d.code == "DT0386")
            .map(|(_, d)| &src[d.span.range.start..][..1])
            .collect();
        assert_eq!(choices, ["g"], "{n} links");
        let class = |line: &String| line.rsplit(" : ").next().unwrap_or("").to_owned();
        let mut out: Vec<String> = Vec::new();
        for l in report.units.iter().flat_map(|u| &u.lines) {
            if l.starts_with("constant ") {
                out.push(l.clone());
            } else if l.contains("(1 to 6)") || l.contains(" + 1") {
                let c = class(l);
                if out.last() != Some(&c) {
                    out.push(c);
                }
            }
        }
        (out, s.take_steps().get("static class").copied().unwrap_or(0))
    };
    on_a_small_stack(move || {
        let short = classes(3).0;
        assert_eq!(
            short,
            [
                // The choices of the architecture, whose unit comes first.
                "local",
                "global",
                "constant c : local subtype local",
                "constant g : global subtype local",
                "constant r : local subtype local",
                "local",
                "constant q : global subtype global",
                "global",
                "constant l : local subtype local",
                "local",
                "global",
                "constant o : local subtype local",
                "local"
            ]
        );
        assert_linear_in_links("classes", |n| {
            let (long, steps) = classes(n);
            assert_eq!(long, short, "{n} links");
            steps
        });
    });
}

/// `n` enumeration types of two literals each and a function of one name
/// per type, with what `more` adds.
fn overloaded_types(n: usize, profile: &str, more: &str) -> String {
    let mut src = String::from("package p is\n");
    for i in 0..n {
        src.push_str(&format!("  type t{i} is (a{i}, b{i});\n  function f{} return t{i};\n", profile.replace('#', &i.to_string())));
    }
    src.push_str(more);
    src.push_str("end package;\n");
    src
}

/// A fixed number of uses of a name with `n` overloads costs work linear in
/// `n`: collecting the callees compares few pairs of them, and the types of
/// an arena are told by one walk over its declarations (issue 116).
#[test]
fn typing_is_linear_in_the_overloads_of_a_name() {
    let calls = "  constant c : t1 := f(a1);\n  constant d : boolean := f(a2) = b2;\n";
    assert_linear("overloads", 1_000, |n| {
        let s = session(&[("p.vhd", "work", &overloaded_types(n, "(x : t#)", calls))]);
        assert!(s.types(false, &[]).diagnostics.is_empty());
        s.exprs(false, &[]);
        let steps = s.take_steps();
        steps["overload comparison"] + steps["type member"]
    });
}

/// The literals of an enumeration type, the elements of a record type and
/// the types of a package are each found by one walk over the declarations
/// of their arena (issue 116).
#[test]
fn typing_is_linear_in_the_types_and_literals_of_a_package() {
    let literals = |n: usize| {
        let list: Vec<String> = (0..n).map(|i| format!("l{i}")).collect();
        format!(
            "package p is\n  type t is ({});\n  constant c : t := l1;\n  constant d : t := l{};\nend package;\n",
            list.join(", "),
            n - 1
        )
    };
    let records = |n: usize| {
        let list: String = (0..n)
            .map(|i| format!("  type r{i} is record\n    a, b : integer;\n  end record;\n"))
            .collect();
        format!("package p is\n{list}end package;\n")
    };
    let one_name = |n: usize| {
        let list: String = (0..n).map(|i| format!("  type t{i} is (x, y{i});\n")).collect();
        format!("package p is\n{list}  constant c : t1 := x;\nend package;\n")
    };
    for (what, source) in [
        ("literals", &literals as &dyn Fn(usize) -> String),
        ("records", &records),
        ("types of one literal name", &one_name),
    ] {
        assert_linear(what, 1_000, |n| {
            let s = session(&[("p.vhd", "work", &source(n))]);
            let report = s.exprs(false, &[]);
            assert!(report.types.diagnostics.is_empty());
            s.take_steps().values().sum::<usize>() + s.take_executions().values().sum::<usize>()
        });
    }
}

/// The names of a declaration are collected once for a report, however many
/// of them it places: literals and units listed twice, names repeated in one
/// declaration, and bodies of one protected type (LRM 5.2.2.1, 5.6.1).
#[test]
fn repeated_names_are_reported_in_linear_work() {
    let (small, large) = if cfg!(debug_assertions) {
        (50, 200)
    } else {
        (1_000, 4_000)
    };
    let names = |n: usize, step: usize| {
        let list: Vec<String> = (0..n).map(|i| format!("l{}", i / step)).collect();
        list.join(", ")
    };
    let once = |n: usize| format!("package p is\n  type t is ({});\nend;\n", names(n, n));
    let pairs = |n: usize| format!("package p is\n  type t is ({});\nend;\n", names(n, 2));
    let constants =
        |n: usize| format!("package p is\n  constant {} : bit := '0';\nend;\n", names(n, n));
    let units = |n: usize| {
        let list = "      v = 2 u;\n".repeat(n);
        format!("package p is\n  type t is range 0 to 9\n    units\n      u;\n{list}    end units;\nend;\n")
    };
    let bodies = |n: usize| {
        let list = "  type t is protected body\n  end protected body;\n".repeat(n);
        format!(
            "package p is\n  type t is protected\n  end protected;\nend;\npackage body p is\n{list}end;\n"
        )
    };
    for (what, source, pairs) in [
        ("one literal", &once as &dyn Fn(usize) -> String, false),
        ("literals in pairs", &pairs, true),
        ("names of constants", &constants, false),
        ("units", &units, false),
        ("protected bodies", &bodies, false),
    ] {
        let work = |n: usize| {
            let s = session(&[("p.vhd", "work", &source(n))]);
            let report = s.types(false, &[]);
            let found = report.diagnostics.iter().filter(|(_, d)| d.code == "DT0208");
            let repeats = if pairs { n / 2 } else { n - 1 };
            assert_eq!(found.count(), repeats, "{what}");
            s.take_steps()["defining name"]
        };
        let (a, b) = (work(small), work(large));
        assert!(a >= small, "{what}: only {a} names collected for {small}");
        assert!(b <= a * 5, "{what}: {a} names for {small}, {b} for {large}");
    }
}

/// A type mismatch with `n` candidate types names three of them, has a
/// related site for each of those and the required type, and costs work
/// linear in `n` (issue 194).
#[test]
fn a_mismatch_of_many_candidates_names_few_sites() {
    let bad = "  type want is (w);\n  constant c : want := f;\n";
    assert_linear("candidates", 1_000, |n| {
        let s = session(&[("p.vhd", "work", &overloaded_types(n, "", bad))]);
        let report = s.types(false, &[]);
        let [(_, d)] = report.diagnostics.as_slice() else {
            panic!("{} diagnostics", report.diagnostics.len());
        };
        assert_eq!(
            d.message,
            format!(
                "expression of type t0, t1, t2 or {} other types where type want is required",
                n - 3
            )
        );
        assert_eq!(d.related.len(), 4, "{:?}", d.related);
        s.take_steps().values().sum()
    });
}

/// Expressions nested in as many parentheses as the parser accepts have
/// their values on a stack of 2 MiB: right-deep sums and conjunctions,
/// operators of every precedence inside each level, a chain of operators
/// of rising precedence around each level, nested calls, calls of nested
/// aggregates, and a sum nested in a function body
/// (issue 205).
#[test]
fn expressions_nested_to_the_limit_have_their_values() {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(|| {
            let k = 63;
            let nest = |open: &str, leaf: &str| {
                format!("{}{leaf}{}", open.repeat(k), ")".repeat(k))
            };
            let aggregates = format!("{}0{}", "v((0 => ".repeat(k / 2), "))".repeat(k / 2));
            // The function body is a level of its own.
            let body = format!("{}1{}", "1 + (".repeat(k - 1), ")".repeat(k - 1));
            let src = format!(
                "package p is\n  function f (x : integer) return integer;\n  \
                 constant r : integer := {};\n  constant t : boolean := {};\n  \
                 constant l : integer := {};\n  constant b : boolean := {};\n  \
                 constant w : boolean := {};\nend package;\npackage body p is\n  \
                 function f (x : integer) return integer is\n  \
                 begin\n    return x + 1;\n  end function;\n  \
                 constant c : integer := {};\n  \
                 function v (x : integer_vector) return integer is\n  \
                 begin\n    return x(x'low) + 1;\n  end function;\n  \
                 constant ag : integer := {};\n  function n return integer is\n  \
                 begin\n    return {};\n  end function;\n  constant nr : integer := n;\n\
                 end package body;\n",
                nest("1 + (", "1"),
                nest("true and (", "true"),
                nest("1 - 1 * abs (", "1"),
                nest(
                    "true and 1 < - 1 * 2 ** 1 rem 3 + 4 and abs (- 1) = 1 and (",
                    "true"
                ),
                nest("true and 1 = 1 + 2 * 2 ** boolean'pos (", "true"),
                nest("f(", "0"),
                aggregates,
                body,
            );
            let s = session(&[("p.vhd", "work", &src)]);
            let report = s.eval(false);
            assert!(
                report.exprs.types.diagnostics.is_empty(),
                "{:?}",
                report.exprs.types.diagnostics
            );
            let text = downto::dump::eval(&report, Some(("work", "p")));
            // 1 - |x| for each of the levels around 1.
            let ladder = (0..k).fold(1i64, |x, _| 1 - x.abs());
            for line in [
                format!("  constant work.p.r = {}\n", k + 1),
                "  constant work.p.t = true\n".to_owned(),
                format!("  constant work.p.l = {ladder}\n"),
                format!("  constant work.p(body).c = {k}\n"),
                format!("  constant work.p(body).ag = {}\n", k / 2),
                format!("  constant work.p(body).nr = {k}\n"),
                "  constant work.p.b = true\n".to_owned(),
                "  constant work.p.w = false\n".to_owned(),
            ] {
                assert!(text.contains(&line), "no {line:?} in\n{text}");
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

/// `n` generic packages, the body of each instantiating the next.
fn instantiated_chain(n: usize) -> String {
    let mut src = String::new();
    for i in 0..=n {
        src.push_str(&format!(
            "package p{i} is\n  generic (k : integer);\nend package;\n"
        ));
    }
    for i in 0..n {
        src.push_str(&format!(
            "package body p{i} is\n  package i is new work.p{} generic map (k => 1);\nend package body;\n",
            i + 1
        ));
    }
    src
}

/// Packages whose instances hold instances of each other are searched for
/// once, over each instantiation once, and in strict mode only, which alone
/// reports them (DT0916, LRM 4.9).
#[test]
fn packages_instantiating_each_other_are_searched_for_once_and_in_strict_mode() {
    let run = |n: usize, strict: bool| {
        let src = instantiated_chain(n);
        let mut s = session(&[("t.vhd", "work", &src)]);
        s.set_strict(strict);
        let report = s.resolve(false);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let runs = s.take_executions();
        let of = |what: &str| runs.get(what).copied().unwrap_or(0);
        (
            of("instance cycles"),
            of("instantiated packages"),
            s.take_steps().get("instance edges").copied().unwrap_or(0),
        )
    };
    for n in [10, 200] {
        assert_eq!(run(n, false), (0, 0, 0), "{n} packages");
        assert_eq!(run(n, true), (1, n + 1, n), "{n} packages, strict");
    }
    assert_linear("a chain of instantiated packages", 50, |n| {
        bind_work(&[("t.vhd", "work", &instantiated_chain(n))])
    });
}

/// `n` instances of a component, one in two bound by a configuration
/// specification for its label and the others by one for `all` of theirs.
fn bound_instances(n: usize) -> String {
    let mut src = String::from(
        "entity leaf is end entity;\narchitecture a of leaf is begin end architecture;\n\
         entity top is end entity;\narchitecture rtl of top is\n  component leaf is end component;\n  \
         component other is end component;\n  for all : other use entity work.leaf(a);\n",
    );
    for i in 0..n {
        src.push_str(&format!("  for u{i} : leaf use entity work.leaf(a);\n"));
    }
    src.push_str("begin\n");
    for i in 0..n {
        src.push_str(&format!("  u{i} : leaf;\n  v{i} : other;\n"));
    }
    src.push_str("end architecture;\n");
    src
}

/// The declarations of a region are searched for configuration
/// specifications once for all its instances, and an instance examines only
/// those that apply to it (LRM 7.3.1).
#[test]
fn configuration_specifications_are_collected_once_for_a_region() {
    for n in [10, 200] {
        let s = session(&[("t.vhd", "work", &bound_instances(n))]);
        let report = s
            .elab(&downto::api::ElabRequest::new("work", "top"))
            .expect("root");
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        assert_eq!(report.metrics.instances, 2 * n + 1);
        let steps = s.take_steps();
        let of = |what: &str| steps.get(what).copied().unwrap_or(0);
        // Two components, the specifications and the 2 n labels.
        assert_eq!(of("specification search"), 3 + n + 2 * n, "{n} instances");
        assert_eq!(of("applied specification"), 2 * n, "{n} instances");
    }
}

/// `n` instances of a component bound by one configuration specification
/// that lists all their labels.
fn listed_instances(n: usize) -> String {
    let labels: Vec<String> = (0..n).map(|i| format!("u{i}")).collect();
    let instances: String = labels.iter().map(|u| format!("  {u} : leaf;\n")).collect();
    format!(
        "entity leaf is end entity;\narchitecture a of leaf is begin end architecture;\n\
         entity top is end entity;\narchitecture rtl of top is\n  component leaf is end component;\n  \
         for {} : leaf use entity work.leaf(a);\nbegin\n{instances}end architecture;\n",
        labels.join(", ")
    )
}

/// Configuration specifications (LRM 7.3) find the statements their labels
/// name, and where those and the specifications are written, from one search
/// of the region, and not from one for each label.
#[test]
fn configuration_specifications_find_their_labels_in_linear_work() {
    for (what, src) in [
        (
            "a specification for each instance",
            bound_instances as fn(usize) -> String,
        ),
        ("a specification for all instances", listed_instances),
    ] {
        let run = |n: usize| {
            let s = session(&[("t.vhd", "work", &src(n))]);
            let report = s
                .elab(&downto::api::ElabRequest::new("work", "top"))
                .expect("root");
            assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
            assert_eq!(
                s.take_executions().get("instantiations").copied(),
                Some(1),
                "{what}: the statements of the unit are read once"
            );
            s.take_steps()
        };
        for step in ["label search", "listed item"] {
            assert_linear(&format!("{what}, {step}"), 50, |n| {
                run(n).get(step).copied().expect("a counted step")
            });
        }
    }
}

/// An entity that instantiates itself `n` times with a record type of its
/// generic type as the actual, the statements `more` beside the instance: the
/// type of the innermost instance has 2 to the power of `n` elements, but
/// only `n` different records.
fn records_of_a_generic_type(n: usize, more: &str) -> String {
    format!(
        "entity e is\n  generic (type t; n : natural);\n  port (p : inout t);\nend entity;\n\
         architecture a of e is\n  type r is record\n    a : t;\n    b : t;\n  end record;\n  \
         type ar is array (0 to 0) of r;\n  signal s : r;\n  signal w : ar;\nbegin\n{more}  \
         g : if n > 0 generate\n    u : entity work.e generic map (t => r, n => n - 1) port map (p => s);\n  \
         end generate;\nend architecture;\n\
         entity top is end entity;\narchitecture a of top is\n  signal b : bit;\nbegin\n  \
         u : entity work.e generic map (t => bit, n => {n}) port map (p => b);\nend architecture;\n"
    )
}

/// The subtypes and resolutions of nested instances are shared, and every
/// walk over one visits what it is made of once: a walk or a copy that did
/// not would not end for the 2 to the power of 100 elements here.
#[test]
fn records_of_a_generic_type_are_shared_by_nested_instances() {
    let elab = |n: usize, more: &str| {
        let s = session(&[("t.vhd", "work", &records_of_a_generic_type(n, more))]);
        s.elab(&downto::api::ElabRequest::new("work", "top"))
            .expect("root")
    };
    let copies = "  p <= s.a;\n  process\n    variable v : r;\n  begin\n    v.a := w(0).b;\n    \
                  w(0) <= v;\n    wait;\n  end process;\n";
    for more in ["", copies] {
        let report = elab(100, more);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        assert_eq!(report.metrics.instances, 102);
    }
    // Two sources of an unresolved port (LRM 6.4.2.3).
    let report = elab(100, "  p <= s.a;\n  p <= s.b;\n");
    assert!(
        report.diagnostics.iter().any(|(_, d)| d.code == "DT0458"),
        "{:?}",
        report.diagnostics
    );
}

/// A port of a generic type and its actual have the same subtype, which the
/// checks of the association do not walk: not for the index ranges the port
/// takes from the actual (LRM 5.3.2.2), nor for their matching elements
/// (14.3.5).
#[test]
fn ports_of_a_generic_type_are_associated_in_linear_work() {
    for step in ["filled subtype", "matched subtype"] {
        assert_linear(step, 25, |n| {
            let s = session(&[("t.vhd", "work", &records_of_a_generic_type(n, ""))]);
            let report = s
                .elab(&downto::api::ElabRequest::new("work", "top"))
                .expect("root");
            assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
            assert_eq!(report.metrics.instances, n + 2);
            s.take_steps().get(step).copied().expect("a counted step")
        });
    }
}

/// The types dump finds the object of the alias of a slice from the name
/// itself, not by reading every name of the unit.
#[test]
fn the_object_of_a_slice_alias_is_found_from_its_name() {
    let steps = |n: usize| {
        let mut src = String::from(
            "package p is\n  type mem is array (natural range <>) of bit_vector;\n  \
             signal m : mem(0 to 3)(1 downto 0);\n",
        );
        for i in 0..n {
            src.push_str(&format!("  alias a{i} is m(0 to 1);\n"));
        }
        src.push_str("end package;\n");
        let s = session(&[("p.vhd", "work", &src)]);
        let report = s.types(false, &[]);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        s.take_steps().get("sliced object").copied().unwrap_or(0)
    };
    assert_eq!((steps(10), steps(200)), (10, 200));
}

/// The constraint an object gives the elements of a slice of it is found
/// through a long name, on a small stack, in work linear in its links (LRM
/// 5.3.2.1, 8.5).
#[test]
fn the_object_of_a_slice_alias_is_found_through_a_long_name() {
    on_a_small_stack(|| {
        assert_linear_in_links("alias of slices", |n| {
            let src = format!(
                "package p is\n  type mem is array (natural range <>) of bit_vector;\n  \
                 signal m : mem(0 to 3)(1 downto 0);\n  alias a is m{};\n  \
                 alias b is a(0 to 1);\nend package;\n",
                "(0 to 1)".repeat(n)
            );
            let s = session(&[("p.vhd", "work", &src)]);
            let report = s.types(false, &[]);
            assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
            let text = downto::dump::types(&report, None);
            for name in ["a", "b"] {
                let line = format!("alias work.p.{name} : object work.p.mem(0 to 1)(_)");
                assert!(text.contains(&line), "{n} links: {text}");
            }
            s.take_steps().get("sliced object").copied().unwrap_or(0)
        });
    });
}

/// The steps of checking the statements of `src` and its diagnostics.
fn statement_steps(src: &str) -> (std::collections::BTreeMap<&'static str, usize>, Vec<String>) {
    let s = session(&[("t.vhd", "work", src)]);
    let report = s.eval(false);
    let found = report
        .exprs
        .types
        .diagnostics
        .iter()
        .map(|(_, d)| format!("{}: {}", d.code, d.message))
        .collect();
    (s.take_steps().into_iter().collect(), found)
}

/// An architecture with one case statement over `ty`.
fn one_case(ty: &str, question: &str, choices: impl Iterator<Item = String>) -> String {
    let mut src = format!(
        "library ieee;\nuse ieee.std_logic_1164.all;\nentity e is\n  port (s : in {ty});\nend entity;\n\
         architecture a of e is\nbegin\n  process (s)\n    variable v : natural;\n  begin\n    case{question} s is\n"
    );
    for (i, c) in choices.enumerate() {
        src.push_str(&format!("      when {c} => v := {i};\n"));
    }
    src.push_str(&format!(
        "    end case{question};\n  end process;\nend architecture;\n"
    ));
    src
}

/// The coverage of choices takes work in the number of choices and of
/// their elements, not in the number of values they stand for: ranges that
/// cover INTEGER, and choices of a thousand elements.
#[test]
fn choice_coverage_is_linear_in_the_choices() {
    let (small, large) = if cfg!(debug_assertions) {
        (20, 200)
    } else {
        (400, 4000)
    };
    // The last value is missing, so the whole domain is examined.
    let ranges = |n: usize| {
        let width = (1u64 << 32) / n as u64;
        let low = |i: usize| i as i64 * width as i64 + i64::from(i32::MIN);
        let src = one_case(
            "integer",
            "",
            (0..n).map(|i| {
                let last = i64::from(i32::MAX) - 1;
                let high = if i + 1 == n { last } else { low(i + 1) - 1 };
                if i == 0 {
                    format!("integer'low to {high}")
                } else {
                    format!("{} to {high}", low(i))
                }
            }),
        );
        let (steps, found) = statement_steps(&src);
        assert_eq!(
            found,
            [
                "DT0438: value 2147483647 of the subtype integer of this expression is given by no choice (LRM 10.9)"
            ]
        );
        steps["choice value"]
    };
    assert_eq!((ranges(small), ranges(large)), (small, large));
    let bits = 1024;
    let arrays = |n: usize| {
        let word = |i: usize| format!("\"{:0>bits$}\"", format!("{i:b}"));
        let src = one_case(
            &format!("bit_vector(1 to {bits})"),
            "",
            (0..n).map(word).chain([word(n - 1)]),
        );
        let (steps, found) = statement_steps(&src);
        assert_eq!(
            found,
            ["DT0439: this value is given by more than one choice of this case statement (LRM 10.9)"]
        );
        steps["choice element"]
    };
    assert_eq!(
        (arrays(small / 4), arrays(large / 4)),
        ((small / 4 + 1) * bits, (large / 4 + 1) * bits)
    );
}

/// The choices of a matching case statement are compared by hashing: with
/// one set of `-` positions the work grows with the choices, and with as
/// many sets as choices no value is visited.
#[test]
fn matching_choices_are_compared_by_their_common_elements() {
    let (small, large) = if cfg!(debug_assertions) {
        (16, 128)
    } else {
        (256, 4096)
    };
    let one_mask = |n: usize| {
        let src = one_case(
            "std_logic_vector(1 to 200)",
            "?",
            (0..n)
                .map(|i| format!("\"{:0>100}{}\"", format!("{i:b}"), "-".repeat(100)))
                .chain(["others".to_owned()]),
        );
        let (steps, found) = statement_steps(&src);
        assert!(found.is_empty(), "{found:?}");
        steps["choice pattern"]
    };
    assert_eq!((one_mask(small), one_mask(large)), (small, large));
    // A priority encoder: "1---", "01--", "001-", ..., "000-".
    let n = if cfg!(debug_assertions) { 40 } else { 600 };
    let src = one_case(
        &format!("std_logic_vector(1 to {n})"),
        "?",
        (0..n)
            .map(|i| format!("\"{}1{}\"", "0".repeat(i), "-".repeat(n - i - 1)))
            .chain(["others".to_owned()]),
    );
    let (steps, found) = statement_steps(&src);
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(steps["choice pattern"], n + n * (n - 1));
}

/// The statement checks follow a name in work linear in its links, whether
/// or not its bounds and index values are known: a chain of slices, of
/// elements of slices and of the objects that access values designate (LRM
/// 8.4, 8.5).
#[test]
fn statement_checks_are_linear_in_the_links_of_a_name() {
    for (what, root, link, tail) in [
        ("unknown slices", "g", "(i downto 0)", "(i to 3)"),
        ("slices of a result", "f(i)", "(1 to 6)", "(6 downto i)"),
        ("slices by a range", "g", "(g'range)", "(0 to i)"),
        ("elements", "q", ".s(1)", ".v(i to 3)"),
        ("elements of slices", "q", ".all.s(0 to i)(1)", ".v(i to 3)"),
        ("designated objects", "q", ".s(1 to 3)(i).all", ".v(i to 3)"),
    ] {
        on_a_small_stack(move || {
            assert_linear_in_links(what, |n| {
                let x = format!("{root}{}{tail}", link.repeat(n));
                let src = format!(
                    "entity e is\n  generic (n : natural := 4);\nend entity;\n\
                     architecture a of e is\nbegin\n  process\n    \
                     type node;\n    type ptr is access node;\n    \
                     type list is array (0 to 3) of ptr;\n    \
                     type node is record\n      s : list;\n      v : bit_vector(3 downto 0);\n    \
                     end record;\n    \
                     function f(k : integer) return bit_vector is\n    begin\n      \
                     return \"0\";\n    end function;\n    \
                     variable g : bit_vector(n - 1 downto 0);\n    \
                     variable q : ptr;\n    variable i : natural;\n  begin\n    \
                     g := {x};\n    wait;\n  end process;\nend architecture;\n"
                );
                let (steps, found) = statement_steps(&src);
                // Only the last slice runs against its prefix.
                assert!(
                    matches!(found.as_slice(), [one] if one.starts_with("DT0406: this slice is")),
                    "{what}: {found:?}"
                );
                steps["statement name link"]
            });
        });
    }
}

/// Statements are checked once each, whatever they are nested in, and a
/// chain of short-circuit operators once per operand, on a small stack.
#[test]
fn statements_are_checked_once() {
    on_a_small_stack(|| {
        let work = |n: usize| {
            let mut src = String::from(
                "entity e is\n  port (s : in bit_vector(7 downto 0));\nend entity;\n\
                 architecture a of e is\nbegin\n  process (s)\n    variable v : bit;\n  begin\n",
            );
            let chain = vec!["s(1) = '1'"; n].join(" and ");
            src.push_str(&format!("    if {chain} then v := '1'; end if;\n"));
            for _ in 0..40 {
                src.push_str("    if s(0) = '1' then\n");
            }
            for i in 0..n {
                src.push_str(&format!("    v := s({});\n", i % 8));
            }
            src.push_str(&"    end if;\n".repeat(40));
            src.push_str("  end process;\nend architecture;\n");
            let (steps, found) = statement_steps(&src);
            assert!(found.is_empty(), "{found:?}");
            (steps["statement check"], steps.values().sum::<usize>())
        };
        let (small, large) = if cfg!(debug_assertions) {
            (50, 400)
        } else {
            (500, 4000)
        };
        let ((a, all_a), (b, all_b)) = (work(small), work(large));
        assert_eq!(b - a, large - small, "one check per statement");
        assert!(
            all_b < all_a * (large / small) + 1000,
            "{all_a} steps for {small} statements, {all_b} for {large}"
        );
    });
}

/// The query executions and steps of lowering the design of `text`, whose
/// root is `work.top`, which has no diagnostic.
fn design_work(text: &str) -> usize {
    let (work, unknowns, diagnostics) = design_work_and_unknowns(text);
    assert_eq!((unknowns, diagnostics), (0, 0));
    work
}

/// The same for a design with unknowns, with their number and that of the
/// diagnostics.
fn design_work_and_unknowns(text: &str) -> (usize, usize, usize) {
    let s = session(&[("t.vhd", "work", text)]);
    let mut req = downto::api::ElabRequest::new("work", "top");
    req.max_depth = 1 << 20;
    let report = s.design(&req).expect("root");
    let units = report.design.units.iter();
    let unknowns = units.map(|u| u.unit.unknowns.len()).sum();
    let work = s.take_executions().values().sum::<usize>() + s.take_steps().values().sum::<usize>();
    (work, unknowns, report.diagnostics.len())
}

/// The work of the design stage alone, after the elaboration of `top`, and the
/// unknowns.
fn design_stage_work(text: &str) -> (usize, usize) {
    let s = session(&[("t.vhd", "work", text)]);
    let mut req = downto::api::ElabRequest::new("work", "top");
    req.max_depth = 1 << 20;
    s.elab(&req).expect("root");
    s.take_executions();
    s.take_steps();
    let report = s.design(&req).expect("root");
    let work = s.take_executions().values().sum::<usize>() + s.take_steps().values().sum::<usize>();
    (work, report.design.units.iter().map(|u| u.unit.unknowns.len()).sum())
}

const LEAF: &str = "entity leaf is
  generic (n : natural := 0);
  port (d : in bit; q : out bit_vector(n downto 0));
end entity;
architecture rtl of leaf is
begin
end architecture;
";

/// A design entity `top` with the declarations and statements given.
fn top(declarations: &str, statements: &str) -> String {
    format!(
        "{LEAF}entity top is\nend entity;\narchitecture rtl of top is\n{declarations}\
         begin\n{statements}end architecture;\n"
    )
}

/// `n` instances, each with generics of its own when they are `distinct`.
fn design_instances(n: usize, distinct: bool) -> String {
    let line = |i: usize| {
        let g = if distinct { i } else { i % 4 };
        format!("  u{i} : entity work.leaf generic map ({g}) port map (d => s({i}));\n")
    };
    let s = format!("  signal s : bit_vector(0 to {n});\n");
    top(&s, &(0..n).map(line).collect::<String>())
}

/// An instance with `n` ports, each with a default and an actual.
fn design_ports(n: usize) -> String {
    let list = |f: &dyn Fn(usize) -> String, by: &str| (0..n).map(f).collect::<Vec<_>>().join(by);
    let ports = list(
        &|i| format!("p{i} : in bit_vector({} downto 0) := (others => '0')", i % 8),
        ";\n",
    );
    let maps = list(&|i| format!("p{i} => p{i}"), ",\n");
    format!(
        "entity wide is\n  port (\n{ports});\nend entity;\n\
         architecture rtl of wide is\nbegin\nend architecture;\n\
         entity top is\n  port (\n{ports});\nend entity;\n\
         architecture rtl of top is\nbegin\n\
         u : entity work.wide port map (\n{maps});\nend architecture;\n"
    )
}

/// A design entity that instantiates itself, `n` levels deep.
fn design_levels(n: usize) -> String {
    format!(
        "entity top is\n  generic (n : natural := {n});\n  port (d : in bit := '0');\nend entity;\n\
         architecture rtl of top is\nbegin\n  more : if n > 0 generate\n    \
         u : entity work.top generic map (n - 1) port map (d);\n  \
         end generate;\nend architecture;\n"
    )
}

/// `n` blocks of a generate statement, each with declarations and an
/// instance.
fn design_iterations(n: usize) -> String {
    top(
        &format!("  signal s : bit_vector(1 to {n});\n"),
        "  g : for i in s'range generate\n    signal t : bit_vector(i mod 8 downto 0);\n    \
         constant c : natural := i;\n  begin\n    \
         u : entity work.leaf port map (d => s(i));\n  end generate;\n",
    )
}

/// `n` block statements with headers.
fn design_blocks(n: usize) -> String {
    let block = |i: usize| {
        format!(
            "  b{i} : block is\n    generic (g : natural);\n    generic map (g => {i});\n    \
             port (p : in bit := '0');\n    signal s : bit_vector(g downto 0);\n  \
             begin\n  end block;\n"
        )
    };
    top("", &(0..n).map(block).collect::<String>())
}

/// `n` signals and `n` blocks, each with an attribute of its own, one that
/// `others` gives and one that `all` gives.
fn design_attributes(n: usize) -> String {
    let list = |f: &dyn Fn(usize) -> String| (0..n).map(f).collect::<String>();
    let signals = list(&|i| {
        format!(
            "  signal s{i} : bit;\n  attribute a of s{i} : signal is {i};\n  \
             attribute b of b{i} : label is {i};\n"
        )
    });
    let blocks = list(&|i| {
        format!(
            "  b{i} : block is\n    signal s : bit;\n    attribute a of others : signal is {i};\n  \
             begin\n  end block;\n"
        )
    });
    let declared = "  attribute a : integer;\n  attribute b : integer;\n  attribute c : integer;\n";
    let rest = "  attribute a of others : signal is 1;\n  attribute b of others : signal is 2;\n  \
                attribute c of all : signal is 3;\n  attribute c of all : label is 4;\n";
    top(&format!("{declared}{signals}{rest}"), &blocks)
}

/// `n` instances with a generic of their own that is not known, because of an
/// error of its own or because it is not evaluated.
fn design_unknown_generics(n: usize, error: bool) -> String {
    let actual = |i: usize| match error {
        true => format!("nosuch{i}"),
        false => format!("s'level + {i}"),
    };
    let line = |i: usize| {
        format!(
            "  u{i} : entity work.leaf generic map ({}) port map (d => s);\n",
            actual(i)
        )
    };
    top(
        "  signal s : bit;\n  attribute level : integer;\n  attribute level of s : signal is 7;\n",
        &(0..n).map(line).collect::<String>(),
    )
}

/// A chain of `n` design entities that hand on a generic with an error, each
/// with a constant that reads it.
fn design_unknown_levels(n: usize) -> String {
    let unit = |i: usize| {
        let name = if i == n { "top".to_owned() } else { format!("e{i}") };
        let inner = match i.checked_sub(1) {
            Some(j) => format!("  u : entity work.e{j} generic map (n);\n"),
            None => String::new(),
        };
        format!(
            "entity {name} is\n  generic (n : integer := nosuch{i});\nend entity;\n\
             architecture rtl of {name} is\n  constant c : integer := n + 1;\nbegin\n{inner}\
             end architecture;\n"
        )
    };
    (0..=n).map(unit).collect()
}

/// A chain of `n` constants from one with an error or one that is not
/// evaluated beside an error, each the generic of an instance too.
fn design_unknown_chain(n: usize, error: bool) -> String {
    let first = if error { "nosuch" } else { "s'level" };
    let mut declarations = format!(
        "  signal s : bit;\n  attribute level : integer;\n  attribute level of s : signal is 7;\n  \
         signal wrong : bit_vector(nosuch'range);\n  constant c0 : integer := {first};\n"
    );
    let mut statements = String::new();
    for i in 1..=n {
        let before = i - 1;
        declarations.push_str(&format!("  constant c{i} : integer := c{before} + 1;\n"));
        statements.push_str(&format!(
            "  u{i} : entity work.leaf generic map (c{i}) port map (d => s);\n"
        ));
    }
    top(&declarations, &statements)
}

/// A chain of `n` constants from one with a name that an error in a context
/// clause leaves undeclared.
fn design_unknown_clause(n: usize) -> String {
    let constant = |i: usize| format!("  constant c{i} : integer := c{} + 1;\n", i - 1);
    let chain: String = (1..=n).map(constant).collect();
    let clause = "use work.nosuch.all;\nentity top is";
    top(&format!("  constant c0 : integer := missing;\n{chain}"), "").replace("entity top is", clause)
}

/// The reason of each unknown is found in work linear in the size of the
/// design: for the instances of one design entity, for the levels of a
/// hierarchy and for declarations that depend on one another, where an error
/// is the reason and where none is (DS-12, DS-14).
#[test]
fn causes_are_found_in_linear_work() {
    let n = if cfg!(debug_assertions) { 40 } else { 1_000 };
    let linear = |what: &str, text: &dyn Fn(usize) -> String| {
        assert_linear(what, n, |n| {
            let (work, unknowns, _) = design_work_and_unknowns(&text(n));
            assert!(unknowns >= n, "{what}: {unknowns} unknowns");
            work
        });
    };
    linear("generics with an error", &|n| design_unknown_generics(n, true));
    linear("generics not evaluated", &|n| design_unknown_generics(n, false));
    linear("levels without a generic", &design_unknown_levels);
    linear("a chain with an error", &|n| design_unknown_chain(n, true));
    linear("a chain behind a context clause", &design_unknown_clause);
    linear("a chain not evaluated", &|n| design_unknown_chain(n, false));
}

/// Lowering a design is linear in its size in each direction it grows in
/// (DS-14).
#[test]
fn designs_are_lowered_in_linear_work() {
    let n = if cfg!(debug_assertions) { 40 } else { 1_000 };
    assert_linear("instances of shared units", n, |n| {
        design_work(&design_instances(n, false))
    });
    assert_linear("instances of distinct units", n, |n| {
        design_work(&design_instances(n, true))
    });
    assert_linear("ports", n, |n| design_work(&design_ports(n)));
    assert_linear("levels", n / 2, |n| design_work(&design_levels(n)));
    assert_linear("generated blocks", n, |n| {
        design_work(&design_iterations(n))
    });
    assert_linear("block statements", n, |n| design_work(&design_blocks(n)));
    assert_linear("attributes", n, |n| design_work(&design_attributes(n)));
}

/// A deep hierarchy, a chain of nested blocks and a composite default of
/// many elements are lowered on a small stack (DS-14).
#[test]
fn deep_and_wide_designs_are_lowered_on_a_small_stack() {
    let n = if cfg!(debug_assertions) { 300 } else { 20_000 };
    on_a_small_stack(move || {
        design_work(&design_levels(n));
    });
    on_a_small_stack(|| {
        let deep = 60;
        let open = |i: usize| format!("b{i} : block is\n  signal s : bit;\nbegin\n");
        let blocks: String = (0..deep).map(open).collect();
        design_work(&top("", &(blocks + &"end block;\n".repeat(deep))));
    });
    on_a_small_stack(|| {
        design_work(&top(
            "  signal s : bit_vector(1 to 1000000) := (others => '1');\n",
            "",
        ));
    });
}

/// Signals and a function for the assignments below.
const SIGNALS: &str = "  signal a, b, q : bit;\n  signal c, t : boolean;\n  \
     signal i, m : integer;\n  signal v, w : bit_vector(3 downto 0);\n  \
     function f(x : bit) return bit is\n  begin\n    return x;\n  end function;\n";

/// `n` times what `f` gives for each number, with `by` between them.
fn joined(n: usize, by: &str, f: impl Fn(usize) -> String) -> String {
    (0..n).map(f).collect::<Vec<_>>().join(by)
}

/// What grows, and the design of a given size.
type Growing = (&'static str, fn(usize) -> String);

/// Designs of one or of many concurrent assignments that grow with `n`, all
/// of which is known.
fn design_assignments() -> Vec<Growing> {
    vec![
        ("an operator chain", |n| {
            top(SIGNALS, &format!("  q <= {};\n", joined(n, " xor ", |_| "a".into())))
        }),
        ("an operator chain of different signals", |n| {
            let declared = joined(n, "", |k| format!("  signal s{k} : bit;\n"));
            let chain = joined(n, " xor ", |k| format!("s{k}"));
            top(&(SIGNALS.to_owned() + &declared), &format!("  q <= {chain};\n"))
        }),
        ("a concatenation", |n| {
            let last = n - 1;
            let declared = format!("  signal wide : bit_vector(0 to {last});\n");
            let chain = joined(n, " & ", |_| "a".into());
            top(&(SIGNALS.to_owned() + &declared), &format!("  wide <= {chain};\n"))
        }),
        ("the links of a name", |n| {
            let name = format!("v{}(i)", "(3 downto 0)".repeat(n));
            top(SIGNALS, &format!("  q <= {name};\n"))
        }),
        ("the elements of an aggregate", |n| {
            let last = n - 1;
            let declared = format!("  signal wide : bit_vector(0 to {last});\n");
            let list = joined(n, ", ", |k| if k % 2 == 0 { "a" } else { "b" }.into());
            top(&(SIGNALS.to_owned() + &declared), &format!("  wide <= ({list});\n"))
        }),
        ("the choices of an aggregate", |n| {
            let last = n - 1;
            let declared = format!("  signal wide : bit_vector(0 to {last});\n");
            let list = joined(n, ", ", |k| format!("{k} => a"));
            top(&(SIGNALS.to_owned() + &declared), &format!("  wide <= ({list});\n"))
        }),
        ("the elements of a waveform", |n| {
            let list = joined(n, ", ", |k| format!("a after {k} ns"));
            top(SIGNALS, &format!("  q <= {list};\n"))
        }),
        ("the branches of a conditional assignment", |n| {
            let list = joined(n, " else ", |k| format!("v when i = {k}"));
            top(SIGNALS, &format!("  (a, b, q, t2) <= {list};\n").replace("t2", "e"))
                .replace("signal a,", "signal e, a,")
        }),
        ("the alternatives of a selected assignment", |n| {
            let list = joined(n, ", ", |k| format!("a and b when {k}"));
            top(SIGNALS, &format!("  with i select q <= {list}, b when others;\n"))
        }),
        ("assignments", |n| {
            let declared = format!("  signal wide : bit_vector(0 to {n});\n");
            let list = joined(n, "", |k| {
                format!("  wide({k}) <= v(i) and not a when i > {k} else b;\n")
            });
            top(&(SIGNALS.to_owned() + &declared), &list)
        }),
        ("assignments of generated blocks", |n| {
            let declared = format!("  signal wide : bit_vector(0 to {n});\n");
            let list = format!(
                "  g : for k in 0 to {n} generate\n    wide(k) <= v(k mod 4) and a;\n  end generate;\n"
            );
            top(&(SIGNALS.to_owned() + &declared), &list)
        }),
        ("disconnection specifications", |n| {
            let resolved = "  function wired(x : bit_vector) return bit is\n  begin\n    \
                            return '0';\n  end function;\n";
            let one = |k: usize| {
                format!(
                    "  signal r{k} : wired bit bus;\n  disconnect r{k} : bit after {k} ns;\n"
                )
            };
            let block = format!(
                "  g : block (a = '1') is\n{}  begin\n{}  end block;\n",
                joined(n, "", one),
                joined(n, "", |k| format!("    r{k} <= guarded b;\n")),
            );
            top(&(SIGNALS.to_owned() + resolved), &block)
        }),
        ("calls in one assignment", |n| {
            let declared = joined(n, "", |k| {
                format!(
                    "  function f{k}(x : bit) return bit is\n  begin\n    return x;\n  \
                     end function;\n"
                )
            });
            let chain = joined(n, " xor ", |k| format!("f{k}(a)"));
            top(&(SIGNALS.to_owned() + &declared), &format!("  q <= {chain};\n"))
        }),
    ]
}

/// The same with something in each part that is not known, for an error or
/// for what is not lowered.
fn design_unknown_assignments() -> Vec<Growing> {
    vec![
        ("assignments with an error", |n| {
            let list = joined(n, "", |k| format!("  q <= a and nosuch{k} and b;\n"));
            top(&SIGNALS.replace(", q : bit", " : bit;\n  signal q : resolved_bit"), &list)
                .replace("  signal a", &format!("{RESOLVED}  signal a"))
        }),
        ("calls of functions without a body", |n| {
            let declared = joined(n, "", |k| {
                format!("  function f{k}(x : bit) return bit;
")
            });
            let chain = joined(n, " xor ", |k| format!("f{k}(a)"));
            top(&(SIGNALS.to_owned() + &declared), &format!("  q <= {chain};
"))
        }),
        ("reads of an alias with an error", |n| {
            let declared = format!(
                "  alias wrong is v(9 downto 8);\n  signal wide : bit_vector(0 to {n});\n"
            );
            let list = joined(n, "", |k| format!("  wide({k}) <= wrong(8) and a;\n"));
            top(&(SIGNALS.to_owned() + &declared), &list)
        }),
    ]
}

/// Statements that each hand a constant of `n` elements to a function whose
/// other argument has no value, in each part of an assignment and in a guard
/// condition.
fn design_reads(n: usize) -> String {
    let last = n - 1;
    let declared = format!(
        "  type table is array (0 to {last}) of integer;\n  \
         constant rom : table := (others => 5);\n  \
         signal wide, more : table;\n  \
         function pick(t : table; at : integer) return integer is\n  begin\n    \
         return t(at);\n  end function;\n",
    );
    let one = |k: usize| match k % 6 {
        0 => format!("  wide({k}) <= pick(rom, i);\n"),
        1 => format!("  wide({k}) <= i when pick(rom, i) = 2 else m;\n"),
        2 => format!("  wide({k}) <= more(pick(rom, i));\n"),
        3 => format!("  g{k} : block (pick(rom, i) = {k}) is\n  begin\n  end block;\n"),
        4 => format!("  wide({k}) <= i after pick(rom, i) * 1 ns;\n"),
        _ => "  resolved(pick(rom, i)) <= i;\n".to_owned(),
    };
    let resolved = "  function first(x : integer_vector) return integer is\n  begin\n    \
                    return x(0);\n  end function;\n  \
                    signal resolved : (first) integer_vector(0 to 9);\n";
    let declared = SIGNALS.to_owned() + &declared + resolved;
    top(&declared, &joined(n, "", one))
}

const RESOLVED: &str = "\
  function wired(x : bit_vector) return bit is\n  begin\n    \
  return '0';\n  end function;\n  subtype resolved_bit is wired bit;\n";

/// Assignments and their expressions are lowered in work linear in their
/// size in each direction they grow in, known or not (DS-14).
#[test]
fn assignments_are_lowered_in_linear_work() {
    let n = if cfg!(debug_assertions) { 30 } else { 1_000 };
    for (what, text) in design_assignments() {
        assert_linear(what, n, |n| design_work(&text(n)));
    }
    for (what, text) in design_unknown_assignments() {
        assert_linear(what, n, |n| {
            let (work, unknowns, _) = design_work_and_unknowns(&text(n));
            assert!(unknowns >= n, "{what}: {unknowns} unknowns");
            work
        });
    }
    assert_linear("reads of a large constant", n, |n| {
        let (work, unknowns, _) = design_work_and_unknowns(&design_reads(n));
        assert_eq!(unknowns, 0);
        work
    });
}

/// Long and deep expressions are lowered and printed on a small stack
/// (DS-14).
#[test]
fn long_expressions_are_lowered_on_a_small_stack() {
    let n = if cfg!(debug_assertions) { 1_000 } else { 100_000 };
    on_a_small_stack(move || {
        for (what, text) in design_assignments() {
            if what.starts_with("an operator chain") || what.starts_with("the ") {
                design_work(&text(n));
            }
        }
    });
}

/// A process of the design `top` with the declarations and statements given.
fn process_of(declarations: &str, sensitivity: &str, statements: &str) -> String {
    let given = "  procedure pr(signal x : in bit; y : integer) is\n  begin\n  end procedure;\n";
    let process =
        format!("  process {sensitivity}\n{declarations}  begin\n{statements}  end process;\n");
    top(&(SIGNALS.to_owned() + given), &process)
}

/// Designs of one or of many processes that grow with `n`, all of
/// which is known.
fn design_statements() -> Vec<Growing> {
    vec![
        ("signal assignments", |n| {
            process_of("", "(a)", &joined(n, "", |_| "    q <= a and b;\n".into()))
        }),
        ("variables", |n| {
            let declared = joined(n, "", |k| format!("    variable x{k} : integer := {k};\n"));
            let list = joined(n, "", |k| format!("    x{k} := x{k} + i;\n"));
            process_of(&declared, "(all)", &list)
        }),
        ("a chain of constants", |n| {
            let one = |k: usize| format!("    constant x{} : integer := i + x{k};\n", k + 1);
            let declared = "    constant x0 : integer := 1;\n".to_owned() + &joined(n, "", one);
            process_of(&declared, "(all)", "    null;\n")
        }),
        ("reads of a large constant in statements", |n| {
            let last = n - 1;
            let list = joined(n, "", |k| {
                format!("    i <= rom(m); if rom(m) = {k} then x := rom(i); end if;\n")
            });
            process_of("    variable x : integer;\n", "(all)", &list).replace(
                "  signal a,",
                &format!(
                    "  type table is array (0 to {last}) of integer;\n  \
                     constant rom : table := (others => 5);\n  signal a,"
                ),
            )
        }),
        ("processes", |n| {
            let one = "  process (a) is\n    variable x : bit;\n  begin\n    x := a;\n    \
                       q <= x;\n  end process;\n";
            top(SIGNALS, &one.repeat(n))
        }),
        ("processes of generated blocks", |n| {
            let one = format!(
                "  g : for k in 0 to {n} generate\n    process (a) is\n      \
                 constant c0 : integer := k;\n      variable x : integer := c0;\n    begin\n      \
                 x := x + c0;\n    end process;\n  end generate;\n"
            );
            top(SIGNALS, &one)
        }),
        ("the branches of an if statement", |n| {
            let list = joined(n, "", |k| format!("    elsif i = {k} then q <= a;\n"));
            process_of("", "(all)", &format!("    if c then null;\n{list}    end if;\n"))
        }),
        ("the alternatives of a case statement", |n| {
            let list = joined(n, "", |k| format!("    when {k} => q <= a;\n"));
            let case = format!("    case i is\n{list}    when others => null;\n    end case;\n");
            process_of("", "(all)", &case)
        }),
        ("the choices of an alternative", |n| {
            let list = joined(n, " | ", |k| k.to_string());
            let case = format!("    case i is\n    when {list} => q <= a;\n    \
                                when others => null;\n    end case;\n");
            process_of("", "(all)", &case)
        }),
        ("loops", |n| {
            let one = |k: usize| {
                format!("    l{k} : for k in 0 to 3 loop\n      next l{k} when c;\n      \
                         q <= v(k);\n    end loop;\n")
            };
            process_of("", "(all)", &joined(n, "", one))
        }),
        ("wait statements", |n| {
            let list = joined(n, "", |_| "    wait until a = '1' for 1 ns;\n".into());
            process_of("", "", &list)
        }),
        ("the condition of a wait statement", |n| {
            let list = joined(n, " and ", |_| "a = '1'".into());
            process_of("", "", &format!("    wait until {list};\n"))
        }),
        ("assertions", |n| {
            let one = |k: usize| format!("    assert i = {k} report \"x\" severity note;\n");
            process_of("", "(a)", &joined(n, "", one))
        }),
        ("concurrent assertions", |n| {
            top(SIGNALS, &joined(n, "", |k| format!("  assert i = {k};\n")))
        }),
        ("the branches of a conditional variable assignment", |n| {
            let list = joined(n, " else ", |k| format!("a when i = {k}"));
            process_of("    variable x : bit;\n", "(a)", &format!("    x := {list};\n"))
        }),
        ("the alternatives of a selected variable assignment", |n| {
            let list = joined(n, ", ", |k| format!("a when {k}"));
            let one = format!("    with i select x := {list}, b when others;\n");
            process_of("    variable x : bit;\n", "(a)", &one)
        }),
        ("packages of a process", |n| {
            let declared = joined(n, "", |k| {
                format!("    package p{k} is\n      variable x : integer := {k};\n    end package;\n")
            });
            let list = joined(n, "", |k| format!("    p{k}.x := 1;\n"));
            process_of(&declared, "(a)", &list)
        }),
        ("procedure calls", |n| {
            process_of("", "(all)", &joined(n, "", |_| "    pr(a, i);\n".into()))
        }),
        ("concurrent procedure calls", |n| {
            let one = process_of("", "(all)", "    null;\n");
            one.replace("  process (all)", &("  pr(a, i);\n".repeat(n) + "  process (all)"))
        }),
    ]
}

/// The same with an error or something not lowered in each part.
fn design_unknown_statements() -> Vec<Growing> {
    vec![
        ("statements with an error", |n| {
            let list = joined(n, "", |k| format!("    q <= nosuch{k};\n"));
            process_of("", "(a)", &list)
        }),
        ("variables of a type with an error", |n| {
            let declared = joined(n, "", |k| format!("    variable x{k} : nosuch{k};\n"));
            let list = joined(n, "", |k| format!("    x{k} := x{k};\n"));
            process_of(&declared, "(a)", &list)
        }),
        ("choices with an error", |n| {
            let one = |k: usize| {
                format!("    case i is when nosuch{k} => q <= a; when others => null; end case;\n")
            };
            process_of("", "(all)", &joined(n, "", one))
        }),
        ("conditions with an error", |n| {
            let list = joined(n, "", |k| format!("    elsif nosuch{k} then q <= b;\n"));
            let first = joined(n, "", |_| "    q <= a;\n".into());
            process_of("", "(a)", &format!("    if c then\n{first}{list}    end if;\n"))
        }),
        ("reads of a variable with an error", |n| {
            let declared = "    variable x : nosuch;\n    variable z : integer;\n";
            process_of(declared, "(a)", &joined(n, "", |_| "    z := x + 1;\n".into()))
        }),
    ]
}

/// Processes and their statements are lowered in work linear in their size
/// in each direction they grow in, known or not (DS-14).
#[test]
fn processes_are_lowered_in_linear_work() {
    let n = if cfg!(debug_assertions) { 20 } else { 1_000 };
    for (what, text) in design_statements() {
        assert_linear(what, n, |n| {
            let (work, unknowns, _) = design_work_and_unknowns(&text(n));
            assert_eq!(unknowns, 0, "{what}: unknowns");
            work
        });
    }
    for (what, text) in design_unknown_statements() {
        assert_linear(what, n, |n| {
            let (work, unknowns, _) = design_work_and_unknowns(&text(n));
            assert!(unknowns >= n, "{what}: {unknowns} unknowns");
            work
        });
    }
}

/// Long lists of statements and statements nested as deep as the source may
/// nest them, or deeper, are lowered on a small stack (DS-14).
#[test]
fn deep_and_long_statements_are_lowered_on_a_small_stack() {
    let (long, deep) = if cfg!(debug_assertions) { (300, 1_000) } else { (20_000, 10_000) };
    on_a_small_stack(move || {
        for (what, text) in design_statements() {
            if what.starts_with("the ") || what.starts_with("signal") {
                design_work_and_unknowns(&text(long));
            }
        }
    });
    let nested = |open: &'static str, close: &'static str, n: usize| {
        let body = format!("{}    q <= a;\n{}", open.repeat(n), close.repeat(n));
        process_of("", "(all)", &body)
    };
    on_a_small_stack(move || {
        for (open, close) in [
            ("if c then\n", "end if;\n"),
            ("if c then null; else\n", "end if;\n"),
            ("case i is when 0 => null; when others =>\n", "end case;\n"),
            ("loop\n", "end loop;\n"),
            ("while c loop\n", "end loop;\n"),
            ("for k in 0 to 1 loop\n", "end loop;\n"),
        ] {
            design_work(&nested(open, close, 50));
            // The source is rejected, and what is left of it is lowered.
            let (_, _, diagnostics) = design_work_and_unknowns(&nested(open, close, deep));
            assert!(diagnostics > 0, "{open}: no diagnostic");
        }
    });
}

/// `n` functions with the parameters and the body that `one` gives each, and
/// an assignment that calls the last one with `arguments`.
fn functions(n: usize, arguments: &str, one: impl Fn(usize) -> (String, String)) -> String {
    let declared = joined(n, "", |k| {
        let (parameters, body) = one(k);
        format!("  function f{k}({parameters}) return integer is\n{body}  end function;\n")
    });
    let last = n - 1;
    top(&(SIGNALS.to_owned() + &declared), &format!("  m <= f{last}({arguments});\n"))
}

/// Designs that grow with `n` in their subprograms, all of which is known.
fn design_subprograms() -> Vec<Growing> {
    vec![
        ("the statements of a subprogram", |n| {
            let list = joined(n, "", |k| format!("    y := y + x * {k};\n"));
            let body = format!("    variable y : integer := x;\n  begin\n{list}    return y;\n");
            functions(1, "i", |_| ("x : integer".into(), body.clone()))
        }),
        ("the parameters and variables of a subprogram", |n| {
            let parameters = joined(n, "; ", |k| format!("x{k} : integer := {k}"));
            let declared = joined(n, "", |k| format!("    variable y{k} : integer := x{k};\n"));
            let body = format!("{declared}  begin\n    return y0;\n");
            functions(1, "i", |_| (parameters.clone(), body.clone()))
        }),
        ("a chain of calls", |n| {
            functions(n, "i", |k| {
                let next = match k {
                    0 => "x".into(),
                    _ => format!("f{}(x + 1)", k - 1),
                };
                ("x : integer".into(), format!("  begin\n    return {next};\n"))
            })
        }),
        ("a chain of calls that hand on what shapes the last one", |n| {
            functions(n, "5, v", |k| {
                let next = match k {
                    0 => "y'length + z'length".into(),
                    _ => format!("f{}(x + 1 - 1, z)", k - 1),
                };
                let body = format!(
                    "    variable y : bit_vector(1 to x);\n  begin\n    return {next};\n"
                );
                ("x : integer; z : bit_vector".into(), body)
            })
        }),
        ("subprograms that a subprogram declares", |n| {
            let declared = joined(n, "", |k| {
                format!(
                    "    procedure p{k} is\n    begin\n      y := y + x;\n    end procedure;\n"
                )
            });
            let calls = joined(n, "", |k| format!("    p{k};\n"));
            let body = format!(
                "    variable y : integer;\n{declared}  begin\n{calls}    return y;\n"
            );
            functions(1, "i", |_| ("x : integer".into(), body.clone()))
        }),
        ("functions that a process declares", |n| {
            let declared = joined(n, "", |k| {
                format!(
                    "    function f{k}(x : integer) return integer is\n    begin\n      \
                     return x + {k};\n    end function;\n"
                )
            });
            let calls = joined(n, "", |k| format!("    y := f{k}(y);\n"));
            let process = format!(
                "  process (i)\n    variable y : integer;\n{declared}  begin\n{calls}    m <= y;\n  \
                 end process;\n"
            );
            top(SIGNALS, &process)
        }),
        ("functions with an attribute FOREIGN each", |n| {
            let declared = joined(n, "", |k| {
                format!(
                    "  function f{k}(x : integer) return integer is\n  begin\n    return x;\n  \
                     end function;\n  attribute foreign of f{k} : function is \"f{k}\";\n"
                )
            });
            let calls = joined(n, "", |k| format!("    y := f{k}(y);\n"));
            let process = format!(
                "  process (i)\n    variable y : integer;\n  begin\n{calls}    m <= y;\n  \
                 end process;\n"
            );
            top(&(SIGNALS.to_owned() + &declared), &process)
        }),
        ("package instances in a subprogram of one", |n| {
            let instances = joined(n, "", |k| {
                format!("      package l{k} is new lp generic map (y => {k});\n")
            });
            let calls = joined(n, "", |k| format!("      r := l{k}.lf(r);\n"));
            let declared = format!(
                "  package gp is\n    generic (w : natural);\n    \
                 function outer(n : integer) return integer;\n  end package;\n  \
                 package body gp is\n    function outer(n : integer) return integer is\n      \
                 package lp is\n        generic (y : integer);\n        \
                 function lf(a : integer) return integer;\n      end package;\n      \
                 package body lp is\n        function lf(a : integer) return integer is\n        \
                 begin\n          return a + y + w;\n        end function;\n      \
                 end package body;\n{instances}      variable r : integer := n;\n    begin\n\
                 {calls}      return r;\n    end function;\n  end package body;\n  \
                 package pi is new gp generic map (w => 3);\n"
            );
            top(&(SIGNALS.to_owned() + &declared), "  m <= pi.outer(i);\n")
        }),
        ("aliases of the one before", |n| aliases(n, |_| "bit_vector(7 downto 0)".into())),
        ("aliases with the length of the one before", |n| {
            aliases(n, |k| format!("bit_vector(a{k}'length - 1 downto 0)"))
        }),
        ("aliases without a subtype", |n| aliases(n, |_| String::new())),
        ("subprograms of processes", |n| {
            let one = "  process (all)\n    procedure p is\n    begin\n      m <= i;\n    \
                       end procedure;\n  begin\n    p;\n  end process;\n";
            top(SIGNALS, &one.repeat(n))
        }),
        ("a subprogram of each generated block", |n| {
            let one = format!(
                "  g : for k in 1 to {n} generate\n    function f(x : integer) return integer is\n      \
                 variable y : integer range 0 to k;\n    begin\n      return x + k;\n    \
                 end function;\n    signal s : integer;\n  begin\n    s <= f(i);\n  end generate;\n"
            );
            top(SIGNALS, &one)
        }),
        ("calls with subtypes of their own", |n| {
            let declared = format!(
                "  function f(x : bit_vector) return bit is\n    \
                 variable y : bit_vector(x'range) := x;\n  begin\n    return y(y'low);\n  \
                 end function;\n  signal wide : bit_vector({n} downto 0);\n"
            );
            let one = |k: usize| format!("  wide({k}) <= f(wide({k} downto 0));\n");
            top(&(SIGNALS.to_owned() + &declared), &joined(n, "", one))
        }),
        ("calls with values of their own", |n| {
            let declared = "  function f(x, n : integer) return integer is\n    \
                            variable y : bit_vector(1 to n);\n  begin\n    return y'length + x;\n  \
                            end function;\n";
            let one = |k: usize| format!("  g{k} : block is\n    signal s : integer;\n  begin\n    \
                                          s <= f(i, {k});\n  end block;\n");
            top(&(SIGNALS.to_owned() + declared), &joined(n, "", one))
        }),
        ("instances of a generic package", |n| {
            let declared = "  package gp is\n    generic (k : integer);\n    \
                            function f(x : integer) return integer;\n  end package;\n  \
                            package body gp is\n    function f(x : integer) return integer is\n      \
                            variable y : bit_vector(1 to k);\n    begin\n      return x + y'length;\n    \
                            end function;\n  end package body;\n";
            let list = joined(n, "", |k| {
                format!("  package p{k} is new gp generic map (k => {k});\n")
            });
            let calls = joined(n, " + ", |k| format!("p{k}.f(i)"));
            top(
                &(SIGNALS.to_owned() + declared + &list),
                &format!("  m <= {calls};\n"),
            )
        }),
        ("a function that calls itself", |n| {
            let calls = joined(n, " + ", |k| format!("f0(x - {k})"));
            let body = format!(
                "  begin\n    if x < 0 then return 0; end if;\n    return {calls};\n"
            );
            functions(1, "i", |_| ("x : integer".into(), body.clone()))
        }),
    ]
}

/// A function with a chain of `n` aliases, each of the subtype that `of` gives
/// for the one before and read once.
fn aliases(n: usize, of: impl Fn(usize) -> String) -> String {
    let declared = joined(n, "", |k| {
        let subtype = match of(k) {
            s if s.is_empty() => s,
            s => format!(" : {s}"),
        };
        format!("    alias a{}{subtype} is a{k};\n", k + 1)
    });
    let reads = joined(n, "", |k| format!("    y := a{}(0) xor y;\n", k + 1));
    let declared = format!(
        "  function f(a0 : bit_vector) return bit is\n    variable y : bit;\n{declared}  begin\n\
         {reads}    return y;\n  end function;\n  signal byte : bit_vector(7 downto 0);\n"
    );
    top(&(SIGNALS.to_owned() + &declared), "  q <= f(byte);\n")
}

/// Subprograms are lowered in work linear in their size and number, however
/// they call each other (DS-10, DS-14).
#[test]
fn subprograms_are_lowered_in_linear_work() {
    let n = if cfg!(debug_assertions) { 20 } else { 1_000 };
    for (what, text) in design_subprograms() {
        // The stages before resolve these names in more steps than linear.
        let earlier = what.starts_with("aliases") || what.contains("FOREIGN");
        if !earlier {
            assert_linear(what, n, |n| {
                let (work, unknowns, _) = design_work_and_unknowns(&text(n));
                assert_eq!(unknowns, 0, "{what}: unknowns");
                work
            });
        }
        assert_linear(what, n, |n| {
            let (work, unknowns) = design_stage_work(&text(n));
            assert_eq!(unknowns, 0, "{what}: unknowns");
            work
        });
    }
}

/// A chain of calls takes no more of the native stack the longer it is, and
/// neither does a function that calls itself with an argument of another
/// length each time, whose callees have a limit (DS-14).
#[test]
fn chains_of_calls_are_lowered_on_a_small_stack() {
    let n = if cfg!(debug_assertions) { 200 } else { 2_000 };
    on_a_small_stack(move || {
        for (what, text) in design_subprograms() {
            if what.starts_with("a chain") || what.starts_with("subprograms that") {
                design_work(&text(n));
            }
        }
    });
    let shorter = |n: usize| {
        let declared = format!(
            "  function f(x : bit_vector) return bit is\n    alias y : \
             bit_vector(x'length - 1 downto 0) is x;\n  begin\n    if y'length = 1 then\n      \
             return y(0);\n    end if;\n    return y(0) xor f(y(y'high downto 1));\n  \
             end function;\n  signal wide : bit_vector({n} downto 1);\n"
        );
        top(&(SIGNALS.to_owned() + &declared), "  q <= f(wide);\n")
    };
    let work = |n: usize| design_work_and_unknowns(&shorter(n)).0;
    // A chain of aliases of which the body reads the last alone.
    on_a_small_stack(move || {
        let chain = joined(n, "", |k| {
            format!("    alias a{} : bit_vector(a{k}'length - 1 downto 0) is a{k};\n", k + 1)
        });
        let declared = format!(
            "  function f(a0 : bit_vector) return bit is\n{chain}  begin\n    \
             return a{n}(0);\n  end function;\n  signal byte : bit_vector(7 downto 0);\n"
        );
        design_work(&top(&(SIGNALS.to_owned() + &declared), "  q <= f(byte);\n"));
    });
    // Beyond the limit a longer argument has no more callees.
    let (some, more) = (work(300), work(3_000));
    assert!(more < some + some / 10, "{some} steps for 300 bits, {more} for 3000");
    on_a_small_stack(move || {
        design_work(&shorter(n));
    });
}

/// Functions declared in each other, each of which calls itself with another
/// value at every level: their callees are linear in the number of functions,
/// not a power of it (DS-14).
#[test]
fn nested_recursive_functions_have_callees_in_linear_number() {
    let nested = |depth: usize| {
        let mut body = String::from("return 0");
        for k in (0..depth).rev() {
            let (inner, call) = match k + 1 == depth {
                true => (String::new(), String::new()),
                false => (body, format!(" + f{}(n, x)", k + 1)),
            };
            body = format!(
                "  function f{k}(n : natural; x : bit) return integer is\n    \
                 variable v : bit_vector(n downto 0);\n{inner}  begin\n    \
                 v(n) := x;\n    return f{k}(n + 1, v(n)){call};\n  end function;\n"
            );
        }
        let text = top(&(SIGNALS.to_owned() + &body), "  m <= f0(1, '0');\n");
        let s = session(&[("t.vhd", "work", &text)]);
        let report = s.design(&downto::api::ElabRequest::new("work", "top")).expect("root");
        let units = &report.design.units;
        assert_eq!(units.iter().map(|u| u.unit.unknowns.len()).sum::<usize>(), 0);
        units.iter().map(|u| u.unit.subprograms.len()).sum::<usize>()
    };
    for depth in [1, 2, 3, 6] {
        // One shape comes from the statement; one more takes nothing from a
        // call.
        let count = nested(depth);
        assert!(count > 256, "{count} callees");
        assert!(count <= depth * (256 + 1 + 1), "{count} callees at depth {depth}");
    }
}

/// The value of an argument that doubles with each call is no part of a
/// callee once it is large (DS-14).
#[test]
fn values_that_double_with_each_call_end() {
    let text = top(
        "  signal q : integer;\n  function f(s : string; x : bit) return integer is\n    \
         variable v : bit_vector(1 to s'length);\n    \
         variable w : bit_vector(1 to character'pos(s(s'left)));\n  begin\n    \
         if x = '1' then\n      return 0;\n    end if;\n    return f(s & s, x);\n  \
         end function;\n",
        "  q <= f(\"ab\", '0');\n",
    );
    let s = session(&[("t.vhd", "work", &text)]);
    let report = s.design(&downto::api::ElabRequest::new("work", "top")).expect("root");
    let count = report.design.units.iter().map(|u| u.unit.subprograms.len()).sum::<usize>();
    assert!((10..=64).contains(&count), "{count} callees");
}

/// The subtypes of the parameters of a subprogram declared in a library
/// package outside any instance are the same in every block, so they are
/// evaluated once, not for each block; each block elaborates those of its own
/// subprograms (LRM 14.5.3).
#[test]
fn parameter_subtypes_of_library_subprograms_are_kept_across_blocks() {
    let steps = |n: usize, own: bool| {
        let function = "  function f(x : integer range 0 to 9) return natural is\n  \
                        begin\n    return x;\n  end function;\n";
        let declaration = "  function f(x : integer range 0 to 9) return natural;\n";
        let (declaration, library, local) =
            if own { ("", "", function) } else { (declaration, function, "") };
        let src = format!(
            "package p is\n{declaration}  constant z : natural := 0;\nend package;\n\
             package body p is\n{library}end package body;\nuse work.p.all;\n\
             entity leaf is\n  generic (n : natural);\nend entity;\n\
             architecture rtl of leaf is\nbegin\nend architecture;\nuse work.p.all;\n\
             entity top is\nend entity;\narchitecture rtl of top is\nbegin\n  \
             g : for i in 1 to {n} generate\n{local}  begin\n    \
             u : entity work.leaf generic map (n => f(i mod 10));\n  end generate;\n\
             end architecture;\n"
        );
        let s = session(&[("t.vhd", "work", &src)]);
        let report = s.elab(&downto::api::ElabRequest::new("work", "top")).expect("root");
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let steps = s.take_steps();
        steps.get("parameter subtypes").copied().unwrap_or(0)
    };
    let (small, large) = (steps(5, false), steps(50, false));
    assert!(small > 0, "no parameter subtype evaluated");
    assert_eq!(small, large, "{small} for 5 blocks, {large} for 50");
    let (small, large) = (steps(5, true), steps(50, true));
    assert_eq!(large - small, 45 * (small / 5), "{small} for 5 blocks, {large} for 50");
}
