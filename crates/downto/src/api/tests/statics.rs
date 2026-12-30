//! Whether an index or range of a name is static where a call elaborates what
//! it names (LRM 8.1, 9.4), beside the class that typing gives it.
use super::{Session, corpus_inputs, load, pool};
use crate::infer::static_agree::indexes;
use crate::validate::is_generic;

const LOCAL: &str = "elab/sensitivity_of_local_declarations.vhd";
const NAMES: &str = "elab/static_names_by_what_a_call_elaborates.vhd";
const WAITS: &str = "design/wait_conditions_by_what_a_call_elaborates.vhd";
const PRIMARIES: &str = "elab/static_names_by_the_primaries_of_an_index.vhd";
const PRIMARY_WAITS: &str = "design/wait_conditions_by_the_primaries_of_an_index.vhd";

/// The indexes where typing has the wrong answer by the text: the fixture or
/// design, the index and the answer.
const CORRECTED: &[(&str, &str, bool)] = &[
    // `p` has a locally static subtype, so its attribute is a locally static
    // primary (LRM 9.4.2 f), which denotes no object (LRM 9.4.3 b).
    ("branch_predictor", "p'high downto BTB_BITS + 2", true),
    // Each denotes a constant or a function that the call elaborates and is not
    // locally static, or is a subtype with such a bound (LRM 9.4.3, 14.6).
    (PRIMARY_WAITS, "\"-\"(3, n)", false),
    (PRIMARY_WAITS, "f(3)", false),
    (PRIMARY_WAITS, "jr(2) + n", false),
    (PRIMARY_WAITS, "k + n", false),
    (WAITS, "ir", false),
    (WAITS, "k", false),
    (WAITS, "k", false),
    (LOCAL, "two", false),
    // Each once in a function and once in a procedure.
    (PRIMARIES, "\"-\"(3, n)", false),
    (PRIMARIES, "\"-\"(3, n)", false),
    (PRIMARIES, "f(3)", false),
    (PRIMARIES, "f(3)", false),
    (PRIMARIES, "jr(2) + n", false),
    (PRIMARIES, "jr(2) + n", false),
    (PRIMARIES, "k + n", false),
    (PRIMARIES, "k + n", false),
    (NAMES, "1 to k + n", false),
    (NAMES, "ir", false),
    (NAMES, "ir", false),
    (NAMES, "jr", false),
    (NAMES, "k", false),
    (NAMES, "k", false),
    // The length of a subtype with a locally static bound (LRM 9.4.2 f, h).
    (NAMES, "k", true),
];

/// An index is decided as its class in typing says or is not known, but for
/// those where the text says otherwise: over the lit fixtures and the corpus,
/// the answer changes only for the ones listed above.
#[test]
fn a_static_index_stays_static_or_is_unknown() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut inputs = corpus_inputs(&root);
    let lit = root.join("lit");
    let mut dirs = vec![lit.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let parts = text.split("-- FILE: ").skip(1).map(|p| {
                let (name, source) = p.split_once('\n').unwrap_or((p, ""));
                // `LIB=PART` on a RUN line gives the library.
                let library = text
                    .split_whitespace()
                    .filter_map(|w| w.split_once('='))
                    .find(|(l, p)| *p == name && !l.starts_with('-'));
                let library = library.map_or("work", |(l, _)| l).to_ascii_lowercase();
                (name.to_owned(), library, source.to_owned())
            });
            let name = path.strip_prefix(&lit).unwrap().display().to_string();
            inputs.push((name.replace('\\', "/"), parts.collect()));
        }
    }
    let found = pool::map(
        &inputs,
        |(n, _)| n.clone(),
        Session::default,
        |s, input| {
            let s = load(s, input);
            indexes(&s.db, s.project, is_generic)
        },
    );
    let mut count = [0; 2];
    let mut other = Vec::new();
    for ((name, _), found) in inputs.iter().zip(found) {
        for i in found {
            count[usize::from(i.decided.is_none())] += 1;
            if i.decided.is_some_and(|d| d != i.typing) {
                other.push((name.clone(), i.text, !i.typing));
            }
        }
    }
    println!("{} decided, {} not known", count[0], count[1]);
    assert!(count[0] > 3000, "{count:?}");
    other.sort();
    let want: Vec<_> = CORRECTED
        .iter()
        .map(|(f, t, s)| ((*f).to_owned(), (*t).to_owned(), *s))
        .collect();
    assert_eq!(other, want, "{other:#?}");
}

/// What the text says of an expression.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    Local,
    Global,
    /// The text leaves it open.
    Open,
    None,
}
use Class::{Global, Local, None as Not, Open};

/// An expression with its class, and whether a primary of it denotes an object
/// or a function that a call elaborates.
#[derive(Clone)]
struct Term(String, Class, bool);

/// Whether an operand is of a universal type. Between two of these the context
/// decides which operator it is.
fn is_universal(t: &str) -> bool {
    let t = t.trim_start_matches('(').trim_end_matches(')');
    t == "2" || !t.contains('(') && t.ends_with("'length")
}

impl Term {
    /// One of primaries whose least class is `class`: not static with such a
    /// primary, unless it is locally static as a whole (LRM 9.4.3).
    fn of(text: String, class: Class, call: bool) -> Self {
        match call && matches!(class, Global | Open) {
            true => Self(text, Not, call),
            false => Self(text, class, call),
        }
    }

    /// As a primary that denotes no object itself (LRM 9.4.3 b).
    fn primary(self) -> Self {
        let call = self.2 && self.1 != Local;
        Self(self.0, self.1, call)
    }
}

/// The answer is the one of the text for each expression of a grammar: names of
/// each kind, in parentheses, conversions, qualified expressions and calls, and
/// under operators that are predefined or that the subprogram declares.
#[test]
fn indexes_of_a_subprogram_are_static_by_the_text() {
    let term = |t: &str, c, call| Term::of(t.to_owned(), c, call);
    let names = [
        term("2", Local, false),
        term("n", Global, false),
        term("k", Local, true),
        term("kn", Not, true),
        term("i", Global, true),
        term("x", Not, true),
        term("ak", Local, true),
        term("an", Global, false),
        term("v'length", Local, false),
        term("st'length", Global, false),
        term("s2'length", Local, false),
        term("ir'high", Local, false),
        term("jr'high", Global, false),
        term("tb'length", Local, false),
        term("tn'length", Global, true),
        term("a'length", Global, true),
        term("v'ua", Local, false),
        term("v'ub", Global, false),
        term("tk(1)", Local, true),
        term("minimum(k, 2)", Local, false),
    ];
    // The text before the operand, the class of what that names, and whether
    // it is a function of the call or a locally static subtype with a primary
    // of the call.
    let around = [
        ("(", Local, false),
        ("natural(", Local, false),
        ("natural'(", Local, false),
        ("ir(", Local, true),
        ("ir'(", Local, true),
        ("i3(", Local, true),
        ("jr(", Not, false),
        ("nr'(", Global, false),
        ("gf(", Global, false),
        ("lf(", Not, true),
        ("li(", Not, true),
    ];
    let wrap = |t: &Term, (open, class, call): (&str, Class, bool)| {
        let whole = t.1.max(class);
        // Whether a locally static subtype is a globally static one with a
        // primary of a call, the text does not say.
        let whole = match whole {
            Global if class == Local && call => Open,
            w => w,
        };
        Term::of(format!("{open}{})", t.0), whole, t.2 || class == Not).primary()
    };
    let mut terms = names.to_vec();
    for t in &names {
        terms.extend(around.iter().map(|w| wrap(t, *w)));
    }
    let two = terms.clone();
    for (i, a) in two.iter().enumerate() {
        for (j, b) in names.iter().enumerate() {
            let (op, class) = [("+", Local), ("*", Global), ("/", Not)][(i + j) % 3];
            if is_universal(&a.0) && is_universal(&b.0) {
                continue;
            }
            let class = a.1.max(b.1).max(class);
            let t = Term::of(format!("{} {op} {}", a.0, b.0), class, a.2 || b.2);
            terms.push(wrap(&t, around[(i + 5 * j) % around.len()]));
            terms.push(t);
        }
    }
    let mut text = "\
entity e is generic (n : natural := 1); end entity;
architecture x of e is
  signal v : bit_vector(0 to 7);
  attribute ua, ub : integer;
  attribute ua of v : signal is 3;
  attribute ub of v : signal is n;
  subtype nr is natural range 0 to n + 100;
  function gf (a : integer) return integer is begin return a; end function;
  impure function f (i : natural; a : bit_vector) return bit is
    type numbers is array (natural range <>) of natural;
    constant k : natural := 2;
    constant kn : natural := n;
    constant tk : numbers(0 to 3) := (1, 2, 3, 4);
    constant tb : bit_vector(0 to k) := \"000\";
    constant tn : bit_vector(0 to n) := (others => '0');
    alias ak : natural is k;
    alias an : natural is n;
    subtype ir is natural range 0 to k;
    subtype i3 is ir;
    subtype jr is natural range 0 to k + n;
    subtype st is bit_vector(0 to i);
    subtype s2 is bit_vector(0 to k);
    variable x : natural;
    variable b : bit;
    function \"*\" (a, b : integer) return integer is begin return a + 2; end function;
    impure function \"/\" (a, b : integer) return integer is begin return a + 2; end function;
    function lf (a : integer) return integer is begin return a; end function;
    impure function li (a : integer) return integer is begin return a; end function;
  begin
"
    .replace("ua, ub : integer", "ua : integer; attribute ub : integer");
    for t in &terms {
        text.push_str(&format!("    b := v({});\n", t.0));
    }
    text.push_str("    return b;\n  end function;\nbegin\nend architecture;\n");
    let mut s = Session::default();
    let input = ("t".to_owned(), vec![("t.vhd".into(), "work".into(), text)]);
    let s = load(&mut s, &input);
    let errors = s.exprs(false, &[]).types.typing;
    assert!(errors.is_empty(), "{errors:?}");
    let found: Vec<_> = indexes(&s.db, s.project, is_generic);
    let found: std::collections::HashMap<_, _> =
        found.iter().map(|i| (i.text.as_str(), i.decided)).collect();
    let mut wrong = Vec::new();
    for t in &terms {
        let want = match t.1 {
            Local | Global => Some(true),
            Open => None,
            Not => Some(false),
        };
        let got = found[t.0.as_str()];
        if got != want {
            wrong.push(format!("{}: {got:?}, by the text {want:?}", t.0));
        }
    }
    let n = wrong.len();
    assert!(
        wrong.is_empty(),
        "{n} of {}:\n{}",
        terms.len(),
        wrong[..n.min(60)].join("\n")
    );
}
