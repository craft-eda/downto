//! Following more forms of names in static classification may only raise
//! a class to the one the text gives: every DT0386 that main reported
//! before the forms were followed is still reported, except the reports
//! that the text shows false, listed here with the reason.
//!
//! The inputs are the `static` lit fixtures, run as their RUN lines name
//! their files but in default mode, and a generated set of aliases and
//! attribute prefixes of every form of name. Main's reports for them are
//! recorded in `fixtures/static_main_dt0386.txt`, made by running this
//! test with `DOWNTO_SUPERSET_RECORD` set to the path of main's `downto`
//! binary (at 85e5488); the file only gains lines when inputs are added.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The DT0386 reports of main that the text shows false, by input and by
/// the words of main's message that name the alias or attribute.
const FALSE_ON_MAIN: &[(&str, &str, &str)] = &[
    (
        "static/static_element_attribute_local_prefix.vhd",
        "of s2 is",
        "'ELEMENT of an array type of a locally static element subtype (#153)",
    ),
    (
        "static/static_element_attribute_local_prefix.vhd",
        "of k is",
        "a constant of a locally static 'ELEMENT subtype (#153)",
    ),
    (
        "static/diag_static_subtype_attribute_choice.vhd",
        "of ls is",
        "'SUBTYPE of a signal of a locally static subtype (#153)",
    ),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of a2 is", "slice, LRM 8.5"),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of ai is", "indexed name, LRM 8.4"),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of aee is", "element of an element, LRM 8.4"),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of ass is", "slice of a slice, LRM 8.5"),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of aa is", "alias of an alias, LRM 6.6.2"),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of ax is", "locally static external indication, LRM 8.7"),
    ("static/diag_static_alias_unfollowed_forms.vhd", "of at is", "'DELAYED, LRM 16.2.4"),
    (
        "static/diag_static_alias_designated_and_bound_forms.vhd",
        "of dl is",
        "dereference of a locally static designated subtype, LRM 5.3.2.2",
    ),
    ("static/diag_static_alias_name_forms.vhd", "of a2 is", "slice, LRM 8.5"),
    ("static/diag_static_alias_name_forms.vhd", "of ai is", "indexed name, LRM 8.4"),
    ("static/diag_static_alias_name_forms.vhd", "of aee is", "element of an element, LRM 8.4"),
    ("static/diag_static_alias_name_forms.vhd", "of ass is", "slice of a slice, LRM 8.5"),
    ("static/diag_static_alias_name_forms.vhd", "of aa is", "alias of an alias, LRM 6.6.2"),
    ("static/diag_static_alias_name_forms.vhd", "of at is", "'DELAYED, LRM 16.2.4"),
    ("static/diag_static_alias_name_forms.vhd", "of ax is", "locally static external indication, LRM 8.7"),
];

/// The aliases of [`generated`] whose subtype the text shows locally static,
/// so that main's reports for them are false, by number and reason.
const GENERATED_LOCAL: &[(&[usize], &str)] = &[
    (
        &[2, 3, 8, 9, 20, 21, 32, 33, 44, 45, 63, 69],
        "a slice of a locally static range of an object whose element subtype is locally static, LRM 8.5",
    ),
    (
        &[18, 19, 30, 31],
        "an element of a locally static record object, or one its record constraint makes locally static, LRM 5.3.3",
    ),
    (&[61], "a dereference of a locally static designated subtype, LRM 5.3.2.2"),
    (
        &[72, 73, 76, 77, 84, 85, 92, 93, 100, 101, 113, 117],
        "an indexed name of an object whose element subtype is locally static, LRM 8.4",
    ),
    (
        &[74, 75, 78, 79, 82, 83, 86, 87, 94, 95, 102, 103, 106, 107, 115, 119],
        "a slice of a locally static range of an element whose own element is BIT, LRM 8.4, 8.5",
    ),
    (&[126, 129], "an external name of a locally static indication, LRM 8.7"),
];

/// One input: its name and its files, in the order they are analysed.
struct Input {
    name: String,
    files: Vec<(String, String)>,
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            out.push(path);
        }
    }
}

/// The files a fixture's RUN line hands `downto static`, with their text.
fn fixture(root: &Path, path: &Path) -> Input {
    let text = std::fs::read_to_string(path).unwrap();
    let mut sections: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("-- FILE: ") {
            sections.push((name.trim().to_owned(), String::new()));
        } else if let Some((_, body)) = sections.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    let run = text
        .lines()
        .find_map(|l| l.split_once("downto static ").map(|(_, r)| r.to_owned()))
        .unwrap_or_default();
    let args: Vec<&str> = run
        .split_whitespace()
        .take_while(|a| !a.starts_with("2>") && *a != "|")
        .filter(|a| !a.starts_with('-'))
        .collect();
    let files = args
        .iter()
        .map(|a| {
            if *a == "%s" {
                ("t.vhd".to_owned(), text.clone())
            } else {
                let body = sections
                    .iter()
                    .find(|(n, _)| n == a)
                    .map(|(_, b)| b.clone())
                    .unwrap_or_default();
                ((*a).to_owned(), body)
            }
        })
        .collect();
    let name = path.strip_prefix(root).unwrap().display().to_string();
    Input { name, files }
}

/// An entity whose process declares an alias of every form of object name
/// over objects of every kind, with and without a subtype indication, and
/// uses `'LENGTH`, `'ELEMENT'LENGTH` and `'SUBTYPE'LENGTH` of each as a case
/// choice.
fn generated() -> Input {
    let pkg = "package gp is\n  type uu is array (natural range <>) of bit_vector;\n  \
               type recu is record f : uu; end record;\n  \
               type recb is record b : bit_vector; end record;\n  \
               function fn (x : natural) return natural;\nend;\n\
               package body gp is\n  function fn (x : natural) return natural is begin return x; end;\nend;\n";
    let mut src = String::from(pkg);
    src.push_str(
        "use work.gp.all;\nentity gen is\n  generic (g : natural := 3; gr : recb := (b => \"0101\"));\n  \
         port (pr : in recu; pb : in recb; pu : in uu);\nend;\narchitecture a of gen is\n  \
         constant cg : uu(0 to g)(3 downto 0) := (others => x\"0\");\n  \
         constant cl : uu(0 to 1)(3 downto 0) := (others => x\"0\");\n  \
         constant ce : uu(0 to 1)(g downto 0) := (others => (others => '0'));\n  \
         constant cru : recu := (f => (0 => x\"0\"));\n  \
         constant crg : recb := (b => (0 to g => '0'));\n  \
         signal sr : recu(f(0 to g)(3 downto 0));\n  \
         signal sl : recu(f(0 to 1)(3 downto 0));\n  \
         signal su : uu(0 to 1)(3 downto 0);\n  \
         type acu is access uu;\n  \
         type acl is access uu(0 to 1)(3 downto 0);\n  \
         type acg is access uu(0 to g)(3 downto 0);\nbegin\n  process\n    \
         variable n : integer := 0;\n    variable vu : acu;\n    variable vl : acl;\n    variable vg : acg;\n",
    );
    // Objects of type `uu`, as names of every form.
    let bases = [
        "cg", "cl", "ce", "cru.f", "sr.f", "sl.f", "pr.f", "su", "pu", "vu.all", "vl.all",
        "vg.all",
    ];
    let mut uu_names: Vec<String> = Vec::new();
    let mut bv_names: Vec<String> = Vec::new();
    for b in bases {
        uu_names.push(b.to_owned());
        uu_names.push(format!("{b}(0 to 1)"));
        uu_names.push(format!("{b}(0 to g)"));
        bv_names.push(format!("{b}(1)"));
        bv_names.push(format!("{b}(1)(0 to 1)"));
    }
    for b in ["pb.b", "gr.b", "crg.b"] {
        bv_names.push(b.to_owned());
    }
    let externals_uu = [
        "<<signal .gen.su : uu(0 to 1)(3 downto 0)>>",
        "<<signal .gen.su : uu(0 to g)(3 downto 0)>>",
        "<<signal .gen.su : uu>>",
    ];
    let externals_bv = [
        "<<signal .gen.q : bit_vector(3 downto 0)>>",
        "<<signal .gen.q : bit_vector(g downto 0)>>",
        "<<signal .gen.q : bit_vector(g - 1 downto 0)>>",
        "<<signal .gen.q : bit_vector(fn(g) downto 0)>>",
        "<<signal .gen.q : bit_vector(fn(3) downto 0)>>",
        "<<signal .gen.q : bit_vector(integer(g) downto 0)>>",
        "<<signal .gen.q : bit_vector(crg.b'high downto 0)>>",
        "<<signal .gen.q : bit_vector>>",
    ];
    let mut choices = String::new();
    let mut i = 0;
    let mut alias = |decl: String, element: bool, src: &mut String, choices: &mut String| {
        src.push_str(&format!("    alias x{i}{decl};\n"));
        choices.push_str(&format!("      when x{i}'length + {} => null;\n", 3 * i));
        choices.push_str(&format!("      when x{i}'subtype'length + {} => null;\n", 3 * i + 1));
        if element {
            choices.push_str(&format!("      when x{i}'element'length + {} => null;\n", 3 * i + 2));
        }
        i += 1;
    };
    for n in &uu_names {
        alias(format!(" is {n}"), true, &mut src, &mut choices);
        alias(format!(" : uu is {n}"), true, &mut src, &mut choices);
    }
    for n in &bv_names {
        alias(format!(" is {n}"), false, &mut src, &mut choices);
        alias(format!(" : bit_vector is {n}"), false, &mut src, &mut choices);
    }
    for n in externals_uu {
        alias(format!(" is {n}"), true, &mut src, &mut choices);
    }
    for n in externals_bv {
        alias(format!(" is {n}"), false, &mut src, &mut choices);
    }
    src.push_str("  begin\n    case n is\n");
    src.push_str(&choices);
    src.push_str("      when others => null;\n    end case;\n    wait;\n  end process;\nend;\n");
    Input {
        name: "generated/forms.vhd".to_owned(),
        files: vec![("t.vhd".to_owned(), src)],
    }
}

/// The DT0386 lines `tool` prints for `input`, each as `file:range message`.
fn reports(tool: &Path, input: &Input, n: usize) -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("downto-superset-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, body) in &input.files {
        std::fs::write(dir.join(name), body).unwrap();
    }
    let out = std::process::Command::new(tool)
        .arg("static")
        .args(input.files.iter().map(|(n, _)| n))
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .chain(String::from_utf8_lossy(&out.stderr).lines())
        .filter(|l| l.contains("error[DT0386]"))
        .map(str::to_owned)
        .collect()
}

fn inputs() -> Vec<Input> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let mut paths = Vec::new();
    collect(&root.join("static"), &mut paths);
    paths.sort();
    let mut out: Vec<Input> = paths.iter().map(|p| fixture(&root, p)).collect();
    out.push(generated());
    out
}

#[test]
fn every_report_of_main_is_kept_unless_the_text_shows_it_false() {
    let baseline = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/static_main_dt0386.txt");
    let inputs = inputs();
    if let Some(tool) = std::env::var_os("DOWNTO_SUPERSET_RECORD") {
        let mut text = String::new();
        for (n, input) in inputs.iter().enumerate() {
            for line in reports(Path::new(&tool), input, n) {
                text.push_str(&format!("{}\t{line}\n", input.name));
            }
        }
        std::fs::write(&baseline, text).unwrap();
        return;
    }
    let tool = Path::new(env!("CARGO_BIN_EXE_downto"));
    let main = std::fs::read_to_string(&baseline).unwrap();
    let mut head: BTreeSet<(String, String)> = BTreeSet::new();
    for (n, input) in inputs.iter().enumerate() {
        for line in reports(tool, input, n) {
            let at = line.split(": error").next().unwrap_or_default().to_owned();
            head.insert((input.name.clone(), at));
        }
    }
    let mut listed: Vec<(String, String, &str)> = FALSE_ON_MAIN
        .iter()
        .map(|(f, w, why)| ((*f).to_owned(), (*w).to_owned(), *why))
        .collect();
    for (numbers, why) in GENERATED_LOCAL {
        for n in *numbers {
            listed.push(("generated/forms.vhd".to_owned(), format!("of x{n} is"), why));
        }
    }
    let mut lost = Vec::new();
    let mut allowed = BTreeSet::new();
    for entry in main.lines() {
        let Some((name, line)) = entry.split_once('\t') else {
            continue;
        };
        let at = line.split(": error").next().unwrap_or_default().to_owned();
        if head.contains(&(name.to_owned(), at)) {
            continue;
        }
        match listed
            .iter()
            .position(|(f, words, _)| f == name && line.contains(words.as_str()))
        {
            Some(i) => {
                allowed.insert(i);
            }
            None => lost.push(entry.to_owned()),
        }
    }
    assert!(lost.is_empty(), "reports of main lost:\n{}", lost.join("\n"));
    // Each listed report is one that main gives and that is gone, so the
    // list holds no stale entry.
    let stale: Vec<_> = (0..listed.len())
        .filter(|i| !allowed.contains(i))
        .map(|i| &listed[i])
        .collect();
    assert!(stale.is_empty(), "listed but not removed: {stale:?}");
}
