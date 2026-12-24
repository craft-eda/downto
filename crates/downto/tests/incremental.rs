//! Incremental analysis against fresh sessions. After every edit of a
//! random sequence, a long-lived session reports exactly what a fresh
//! session over the same texts reports: the bind, types, exprs, static and
//! eval dumps and their diagnostics. What resolution gives must not depend on
//! the edit history, nor on the order in which its queries run.
//!
//! Two generators edit packages, an entity and their use clauses: the
//! first as in the defect report it comes from, the second also naming
//! packages from inside packages, by aliases, subtypes and use clauses of
//! declarative parts, so that packages name themselves and each other.
//! The suite runs a few sequences of each. Larger runs:
//! `FUZZ_SEEDS=400 FUZZ_STEPS=30 cargo test --release --test suite
//! incremental:: -- --nocapture`; `FUZZ_FIRST=N FUZZ_SEEDS=N` runs seed N
//! alone. `PAIR_SEED=N`, with `PAIR_WIDE=1` for the second generator,
//! finds the first pair of states (k -> last) of seed N whose single edit
//! already diverges.
mod common;

use downto::SourceId;
use downto::api::Session;
use downto::dump;

/// Sequences and steps of each generator in the suite.
const SEEDS: u64 = 12;
const STEPS: u64 = 12;

/// A xorshift generator; `wide` selects the second generator's edits.
struct Rng {
    state: u64,
    wide: bool,
}

impl Rng {
    fn new(seed: u64, wide: bool) -> Self {
        Self {
            state: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            wide,
        }
    }
    fn next(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn chance(&mut self, k: usize) -> bool {
        self.below(k) == 0
    }
}

#[derive(Clone, Debug)]
enum Decl {
    Const(String, String, String),
    Enum(String, Vec<String>),
    Func(String, String),
    Sub(String, String),
    Incomplete(String),
    Alias(String, String),
    /// A use clause of a declarative part (second generator).
    Use(String),
    /// A nested package (second generator), with the actual of its generic
    /// `k` in a generic map of its header, if it has one.
    Nested(String, Vec<Decl>, Option<String>),
    /// A package instantiation with an optional actual for its generic
    /// `k` (second generator).
    Inst(String, String, Option<String>),
}

#[derive(Clone, Debug)]
struct Pkg {
    name: String,
    uses: Vec<String>,
    decls: Vec<Decl>,
    /// Declares the generic `k` (second generator).
    generic: bool,
    /// The actual of `k` in a generic map of the package header (second
    /// generator): a name that a use clause before the header, or one of
    /// the declarative part after it, may make visible.
    map: Option<String>,
}

/// A new package of `decls` declarations: of the second generator only,
/// with a generic `k` in one of four, and with a header generic map in one
/// of two of those, whose actual is a name, possibly selected from a
/// package.
fn new_pkg(r: &mut Rng, decls: usize) -> Pkg {
    let name = format!("p{}", r.below(5));
    let decls = (0..r.below(decls)).map(|_| rand_decl(r)).collect();
    let generic = r.wide && r.chance(4);
    let map = (generic && r.chance(2)).then(|| {
        if r.chance(2) {
            format!("{}.{}", naming_prefix(r), rand_name(r))
        } else {
            rand_name(r)
        }
    });
    Pkg {
        name,
        uses: vec![],
        decls,
        generic,
        map,
    }
}

/// A context declaration of the second generator: its file slot, name
/// and clauses, each a use clause name or `context L.C`.
type Ctx = (usize, String, Vec<String>);

#[derive(Clone, Debug)]
struct Model {
    /// Per file slot: library, packages, whether the entity lives there.
    files: Vec<(String, Vec<Pkg>, bool)>,
    contexts: Vec<Ctx>,
    ent_uses: Vec<String>,
    ent_decls: Vec<Decl>,
    refs: Vec<String>,
    nested: usize,
}

const NAMES: &[&str] = &[
    "a", "b", "c", "k", "m", "t", "u", "f", "g", "x", "red", "green",
];
const TYPES: &[&str] = &["integer", "boolean", "t", "u", "natural", "bit"];

fn rand_name(r: &mut Rng) -> String {
    // The second generator also declares names of packages, which then
    // hide the packages from their declarations on.
    if r.wide && r.chance(10) {
        return format!("p{}", r.below(5));
    }
    let n = NAMES[r.below(NAMES.len())];
    if r.chance(3) {
        format!("{n}{}", r.below(3))
    } else {
        n.to_owned()
    }
}

fn rand_decl(r: &mut Rng) -> Decl {
    if r.wide && r.chance(3) {
        return naming_decl(r);
    }
    match r.below(7) {
        0 | 1 => Decl::Const(
            rand_name(r),
            TYPES[r.below(TYPES.len())].into(),
            if r.chance(2) {
                "0".into()
            } else {
                rand_name(r)
            },
        ),
        2 => Decl::Enum(
            ["t", "u", "color", "t2"][r.below(4)].into(),
            (0..1 + r.below(3)).map(|_| rand_name(r)).collect(),
        ),
        3 | 4 => Decl::Func(
            ["f", "g", "\"+\"", "red"][r.below(4)].into(),
            TYPES[r.below(TYPES.len())].into(),
        ),
        5 => {
            if r.chance(2) {
                Decl::Sub(rand_name(r), TYPES[r.below(TYPES.len())].into())
            } else {
                Decl::Incomplete(["t", "u", "node"][r.below(3)].into())
            }
        }
        _ => Decl::Alias(rand_name(r), rand_name(r)),
    }
}

/// A name of the second generator denoting a package: through its library,
/// by its simple name, or as `q0` or `q1`, which aliases of packages,
/// nested packages and instances declare, so that its first segment may
/// be made visible from another package; or `@`, which renders as the
/// simple name of the package that writes it, naming itself.
fn naming_prefix(r: &mut Rng) -> String {
    let package = format!("p{}", r.below(5));
    match r.below(6) {
        0 => format!("work.{package}"),
        1 => format!("lib2.{package}"),
        2 => format!("q{}", r.below(2)),
        3 => "@".into(),
        _ => package,
    }
}

/// A declaration of the second generator naming a package: an alias, a
/// subtype or a use clause whose name selects from a package, possibly its
/// own; an alias of a package; a nested package; or an instantiation,
/// possibly with a generic actual selected from another package.
fn naming_decl(r: &mut Rng) -> Decl {
    let prefix = naming_prefix(r);
    let q = format!("q{}", r.below(2));
    match r.below(6) {
        0 => Decl::Use(if r.chance(3) {
            format!("{prefix}.all")
        } else {
            format!("{prefix}.{}", rand_name(r))
        }),
        1 => Decl::Alias(rand_name(r), format!("{prefix}.{}", rand_name(r))),
        2 => Decl::Sub(
            rand_name(r),
            format!("{prefix}.{}", ["t", "u", "color", "t2"][r.below(4)]),
        ),
        3 => Decl::Alias(q, prefix),
        4 => {
            let decls = (0..r.below(3))
                .map(|_| match rand_decl(r) {
                    Decl::Func(n, t) => Decl::Const(n, t, "0".into()),
                    Decl::Nested(n, ..) => Decl::Const(n, "integer".into(), "0".into()),
                    d => d,
                })
                .collect();
            // A header generic map whose actual is the generic itself, a
            // name an outer declaration or a later one of the nested
            // package may give, or a name selected from a package.
            let map = r.chance(3).then(|| match r.below(3) {
                0 => "k".to_owned(),
                1 => rand_name(r),
                _ => format!("{}.{}", naming_prefix(r), rand_name(r)),
            });
            Decl::Nested(q, decls, map)
        }
        _ => {
            let actual = r
                .chance(2)
                .then(|| format!("{}.{}", naming_prefix(r), rand_name(r)));
            Decl::Inst(q, prefix, actual)
        }
    }
}

/// A clause of a context declaration of the second generator.
fn context_clause(r: &mut Rng) -> String {
    let p = format!("p{}", r.below(5));
    match r.below(5) {
        0 => "lib2.all".into(),
        1 => format!("lib2.{p}.all"),
        2 => format!("lib2.{p}.{}", rand_name(r)),
        3 => format!("lib2.{p}"),
        _ => format!("context lib2.c{}", r.below(3)),
    }
}

/// A context declaration of the second generator.
fn rand_context(r: &mut Rng, files: usize) -> Ctx {
    (
        r.below(files),
        format!("c{}", r.below(3)),
        (0..1 + r.below(3)).map(|_| context_clause(r)).collect(),
    )
}

/// `use NAME;`, or a context reference as written.
fn clause(u: &str) -> String {
    if u.starts_with("context ") {
        format!("{u};\n")
    } else {
        format!("use {u};\n")
    }
}

fn render_decl(d: &Decl, body: bool, out: &mut String) {
    match d {
        Decl::Const(n, t, i) => out.push_str(&format!("  constant {n} : {t} := {i};\n")),
        Decl::Enum(n, l) => out.push_str(&format!("  type {n} is ({});\n", l.join(", "))),
        Decl::Func(n, t) => {
            if body {
                out.push_str(&format!(
                    "  function {n}(x : {t}) return {t} is begin return x; end function;\n"
                ))
            } else {
                out.push_str(&format!("  function {n}(x : {t}) return {t};\n"))
            }
        }
        Decl::Sub(n, b) => out.push_str(&format!("  subtype {n} is {b};\n")),
        Decl::Incomplete(n) => out.push_str(&format!(
            "  type {n};\n  type {n}_ptr is access {n};\n  type {n} is record v : integer; end record;\n"
        )),
        Decl::Alias(n, o) => out.push_str(&format!("  alias {n} is {o};\n")),
        Decl::Use(u) => out.push_str(&format!("  use {u};\n")),
        Decl::Nested(n, ds, map) => {
            out.push_str(&format!("  package {n} is\n"));
            if let Some(a) = map {
                out.push_str("  generic (k : integer := 0);\n");
                out.push_str(&format!("  generic map (k => {a});\n"));
            }
            for d in ds {
                render_decl(d, false, out);
            }
            out.push_str("  end package;\n");
        }
        Decl::Inst(n, t, a) => match a {
            Some(a) => out.push_str(&format!(
                "  package {n} is new {t} generic map (k => {a});\n"
            )),
            None => out.push_str(&format!("  package {n} is new {t};\n")),
        },
    }
}

/// Per file slot: its library and text, or None for a removed file.
type Texts = Vec<Option<(String, String)>>;

fn render(m: &Model) -> Texts {
    let mut out = Vec::new();
    for (i, (lib, pkgs, ent)) in m.files.iter().enumerate() {
        let mut s = String::new();
        for (_, name, clauses) in m.contexts.iter().filter(|c| c.0 == i) {
            s.push_str(&format!("context {name} is\n  library lib2;\n"));
            for c in clauses {
                s.push_str(&format!("  {}", clause(c)));
            }
            s.push_str("end context;\n");
        }
        for p in pkgs {
            s.push_str("library lib2; library ieee;\n");
            for u in &p.uses {
                s.push_str(&clause(u));
            }
            s.push_str(&format!("package {} is\n", p.name));
            if p.generic {
                s.push_str("  generic (k : integer := 0);\n");
                if let Some(a) = &p.map {
                    let a = a.replace('@', &p.name);
                    s.push_str(&format!("  generic map (k => {a});\n"));
                }
            }
            let mut decls = String::new();
            for d in &p.decls {
                render_decl(d, false, &mut decls);
            }
            s.push_str(&decls.replace('@', &p.name));
            s.push_str("end package;\n");
            if p.decls.iter().any(|d| matches!(d, Decl::Func(..))) {
                s.push_str(&format!("package body {} is\n", p.name));
                for d in &p.decls {
                    if let Decl::Func(..) = d {
                        render_decl(d, true, &mut s);
                    }
                }
                s.push_str("end package body;\n");
            }
        }
        if *ent {
            s.push_str("library lib2; library ieee;\n");
            for u in &m.ent_uses {
                s.push_str(&clause(u));
            }
            s.push_str("entity e is end entity;\narchitecture a of e is\n");
            let mut decls = String::new();
            for d in &m.ent_decls {
                render_decl(d, true, &mut decls);
            }
            s.push_str(&decls.replace('@', "e"));
            s.push_str("  signal sig : integer;\nbegin\n");
            for k in 0..m.nested {
                s.push_str(&format!("b{k} : block\n"));
                let mut decls = String::new();
                for d in m.ent_decls.iter().take(k + 1) {
                    render_decl(d, true, &mut decls);
                }
                s.push_str(&decls.replace('@', "e"));
                s.push_str("begin\n");
            }
            for (j, r) in m.refs.iter().enumerate() {
                match j % 3 {
                    0 => s.push_str(&format!("  sig <= {r};\n")),
                    1 => s.push_str(&format!("  sig <= f({r});\n")),
                    _ => s.push_str(&format!("  assert {r} = {r};\n")),
                }
            }
            for k in (0..m.nested).rev() {
                s.push_str(&format!("end block b{k};\n"));
            }
            s.push_str("end architecture;\n");
        }
        if s.is_empty() && i % 2 == 1 {
            out.push(None)
        } else {
            out.push(Some((lib.clone(), s)))
        }
    }
    out
}

fn rand_use(r: &mut Rng, m: &Model) -> String {
    let pk: Vec<String> = m
        .files
        .iter()
        .flat_map(|(_, ps, _)| ps.iter().map(|p| p.name.clone()))
        .collect();
    if r.wide && r.chance(6) {
        return format!("context lib2.c{}", r.below(3));
    }
    let lib = ["work", "lib2", "ieee"][r.below(3)];
    if lib == "ieee" {
        return "ieee.std_logic_1164.all".into();
    }
    if r.wide && r.chance(6) {
        return format!("{lib}.all");
    }
    let p = if pk.is_empty() || r.chance(12) {
        "nope".to_owned()
    } else {
        pk[r.below(pk.len())].clone()
    };
    if r.chance(3) {
        format!("{lib}.{p}.{}", rand_name(r))
    } else {
        format!("{lib}.{p}.all")
    }
}

fn initial(r: &mut Rng) -> Model {
    let mut m = Model {
        files: vec![],
        contexts: vec![],
        ent_uses: vec![],
        ent_decls: vec![],
        refs: vec![],
        nested: r.below(3),
    };
    let nf = 2 + r.below(3);
    for i in 0..nf {
        let lib = if r.chance(3) { "lib2" } else { "work" };
        let mut pkgs = vec![];
        for _ in 0..r.below(3) {
            pkgs.push(new_pkg(r, 6));
        }
        m.files.push((lib.into(), pkgs, i == nf - 1));
    }
    for f in 0..m.files.len() {
        for p in 0..m.files[f].1.len() {
            if r.chance(2) {
                let u = rand_use(r, &m);
                m.files[f].1[p].uses.push(u);
            }
        }
    }
    for _ in 0..r.below(4) {
        let u = rand_use(r, &m);
        m.ent_uses.push(u);
    }
    m.ent_decls = (0..r.below(4)).map(|_| rand_decl(r)).collect();
    m.refs = (0..1 + r.below(6)).map(|_| rand_name(r)).collect();
    if r.wide {
        m.contexts = (0..r.below(3)).map(|_| rand_context(r, nf)).collect();
    }
    m
}

/// An edit of the context declarations of the second generator: add or
/// remove one, add or remove a clause, or move one to another file.
fn edit_context(r: &mut Rng, m: &mut Model) -> String {
    let nf = m.files.len();
    if m.contexts.is_empty() || r.chance(4) {
        let c = rand_context(r, nf);
        m.contexts.push(c);
        return "add context".into();
    }
    let i = r.below(m.contexts.len());
    match r.below(4) {
        0 => {
            m.contexts.remove(i);
            "remove context".into()
        }
        1 => {
            let c = context_clause(r);
            m.contexts[i].2.push(c);
            "add context clause".into()
        }
        2 => {
            m.contexts[i].2.pop();
            "remove context clause".into()
        }
        _ => {
            m.contexts[i].0 = r.below(nf);
            "move context".into()
        }
    }
}

fn edit(r: &mut Rng, m: &mut Model) -> String {
    let nf = m.files.len();
    let all_pk: Vec<(usize, usize)> = (0..nf)
        .flat_map(|f| (0..m.files[f].1.len()).map(move |p| (f, p)))
        .collect();
    if r.wide && r.chance(6) {
        return edit_context(r, m);
    }
    match r.below(12) {
        0 if !all_pk.is_empty() => {
            let (f, p) = all_pk[r.below(all_pk.len())];
            let ds = &mut m.files[f].1[p].decls;
            if ds.is_empty() {
                return "noop".into();
            }
            let i = r.below(ds.len());
            let nn = rand_name(r);
            match &mut ds[i] {
                Decl::Const(n, ..)
                | Decl::Sub(n, _)
                | Decl::Alias(n, _)
                | Decl::Incomplete(n)
                | Decl::Nested(n, ..)
                | Decl::Inst(n, ..) => {
                    *n = nn.clone()
                }
                Decl::Enum(n, l) => {
                    if r.chance(2) {
                        *n = nn.clone()
                    } else {
                        l.push(nn.clone())
                    }
                }
                Decl::Func(n, _) => *n = ["f", "g", "\"+\""][r.below(3)].into(),
                Decl::Use(_) => {}
            }
            format!("rename in {f}/{p}")
        }
        1 | 2 if !all_pk.is_empty() => {
            let (f, p) = all_pk[r.below(all_pk.len())];
            let ds = &mut m.files[f].1[p].decls;
            let at = r.below(ds.len() + 1);
            ds.insert(at, rand_decl(r));
            format!("add decl {f}/{p}")
        }
        3 if !all_pk.is_empty() => {
            let (f, p) = all_pk[r.below(all_pk.len())];
            let ds = &mut m.files[f].1[p].decls;
            if !ds.is_empty() {
                let i = r.below(ds.len());
                ds.remove(i);
            }
            format!("remove decl {f}/{p}")
        }
        4 if !all_pk.is_empty() => {
            let (f, p) = all_pk[r.below(all_pk.len())];
            let ds = &mut m.files[f].1[p].decls;
            if ds.len() >= 2 && r.chance(2) {
                let i = r.below(ds.len());
                let j = r.below(ds.len());
                ds.swap(i, j);
                return format!("swap {f}/{p}");
            }
            if !ds.is_empty() {
                let i = r.below(ds.len());
                let d = ds[i].clone();
                ds.push(d);
            }
            format!("dup {f}/{p}")
        }
        5 => {
            if !m.ent_uses.is_empty() && r.chance(2) {
                let i = r.below(m.ent_uses.len());
                m.ent_uses.remove(i);
                "remove ent use".into()
            } else {
                let u = rand_use(r, m);
                m.ent_uses.insert(0, u);
                "add ent use".into()
            }
        }
        6 if !all_pk.is_empty() => {
            let (f, p) = all_pk[r.below(all_pk.len())];
            let u = rand_use(r, m);
            let us = &mut m.files[f].1[p].uses;
            if !us.is_empty() && r.chance(2) {
                us.pop();
            } else {
                us.push(u);
            }
            format!("pkg use {f}/{p}")
        }
        7 if !all_pk.is_empty() => {
            let (f, p) = all_pk[r.below(all_pk.len())];
            let pk = m.files[f].1.remove(p);
            let g = r.below(nf);
            let at = r.below(m.files[g].1.len() + 1);
            m.files[g].1.insert(at, pk);
            format!("move pkg {f}/{p} -> {g}")
        }
        8 => {
            let f = r.below(nf);
            m.files[f].0 = if m.files[f].0 == "work" {
                "lib2".into()
            } else {
                "work".into()
            };
            format!("lib of {f}")
        }
        9 => {
            if r.chance(2) {
                m.ent_decls.push(rand_decl(r));
            } else if !m.ent_decls.is_empty() {
                m.ent_decls.remove(0);
            }
            let i = r.below(m.refs.len());
            m.refs[i] = rand_name(r);
            "ent decl/ref".into()
        }
        10 => {
            let f = r.below(nf);
            if r.chance(3) {
                m.nested = r.below(4);
                return "nesting".into();
            }
            if m.files[f].1.is_empty() || r.chance(2) {
                let p = new_pkg(r, 4);
                m.files[f].1.push(p);
                format!("add pkg {f}")
            } else {
                let i = r.below(m.files[f].1.len());
                if r.chance(2) {
                    m.files[f].1.remove(i);
                } else {
                    m.files[f].1[i].name = format!("p{}", r.below(5));
                }
                format!("rm/rename pkg {f}")
            }
        }
        _ => {
            let g = r.below(nf);
            for x in &mut m.files {
                x.2 = false;
            }
            m.files[g].2 = true;
            format!("move entity -> {g}")
        }
    }
}

/// The recoveries from query cycles that the cuts of name resolution and of
/// instances in units that depend on themselves leave unreachable: those of
/// binding, of instance values and static classes, and of declaration types.
const RECOVERIES: &[&str] = &[
    "binding cycle",
    "instance info cycle",
    "instance static cycle",
    "type cycle",
];

/// Everything compared: the dumps and diagnostics of every stage, static
/// classes included, and the number of [`RECOVERIES`] since the previous
/// snapshot.
fn snapshot(s: &Session) -> String {
    let b = s.resolve(false);
    let mut out = dump::bind(&b, None, true);
    out.push_str(&format!("{:?}\n", b.diagnostics));
    let t = s.types(false, &[]);
    out.push_str(&dump::types(&t, None));
    out.push_str(&format!("{:?}\n", t.diagnostics));
    let x = s.exprs(false, &[]);
    out.push_str(&dump::exprs(&x, None));
    out.push_str(&dump::exprs(&s.statics(), None));
    let e = s.eval(false);
    out.push_str(&dump::eval(&e, None));
    out.push_str(&format!("{:?}\n", e.metrics.diagnostics));
    let e = s.take_executions();
    let recoveries: usize = RECOVERIES
        .iter()
        .map(|k| e.get(k).copied().unwrap_or(0))
        .sum();
    out.push_str(&format!("cycle recoveries: {recoveries}\n"));
    out
}

/// Whether a snapshot's session recovered from no query cycle that a cut
/// should prevent ([`RECOVERIES`]) since the previous snapshot: their
/// fallbacks are not a solution of the queries, so no input may need them.
fn cycle_free(snapshot: &str) -> bool {
    snapshot.ends_with("cycle recoveries: 0\n")
}


/// The first line where an incremental snapshot differs from a fresh one.
fn difference(got: &str, want: &str) -> String {
    let (mut g, mut w) = (got.lines(), want.lines());
    loop {
        match (g.next(), w.next()) {
            (None, None) => return "equal; a cycle recovery".into(),
            (a, b) if a != b => return format!("incremental: {a:?}\nfresh:       {b:?}"),
            _ => {}
        }
    }
}
/// Bring a session holding `prev` to `now`, touching changed slots only.
fn apply(s: &mut Session, prev: &[Option<(String, String)>], now: &[Option<(String, String)>]) {
    for (i, f) in now.iter().enumerate() {
        if prev.get(i) == Some(f) {
            continue;
        }
        match f {
            Some((lib, text)) => {
                s.set_file(SourceId(i as u32), &format!("f{i}.vhd"), lib, text.clone())
            }
            None => s.remove_file(SourceId(i as u32)),
        }
    }
}

fn fresh(texts: &[Option<(String, String)>]) -> String {
    let mut s = Session::default();
    apply(&mut s, &[], texts);
    snapshot(&s)
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// Run the sequences of one generator; the failing ones, described.
fn sequences(wide: bool) -> Vec<String> {
    let first = env("FUZZ_FIRST", 1);
    let seeds = env("FUZZ_SEEDS", SEEDS);
    let steps = env("FUZZ_STEPS", STEPS) as usize;
    let mut failures = Vec::new();
    let mut compared = 0;
    for seed in first..=seeds {
        let mut r = Rng::new(seed, wide);
        let mut m = initial(&mut r);
        let mut s = Session::default();
        let mut prev = render(&m);
        apply(&mut s, &[], &prev);
        if !cycle_free(&snapshot(&s)) {
            failures.push(format!("seed {seed}: a binding cycle at the start\nfiles: {prev:#?}"));
            continue;
        }
        let mut log = Vec::new();
        for step in 0..steps {
            log.push(edit(&mut r, &mut m));
            let now = render(&m);
            apply(&mut s, &prev, &now);
            prev = now.clone();
            // Sometimes bind alone first, to vary what is cached.
            if r.chance(4) {
                let _ = s.resolve(false);
            }
            compared += 1;
            let (got, want) = (snapshot(&s), fresh(&now));
            if got != want || !cycle_free(&got) || !cycle_free(&want) {
                failures.push(format!(
                    "seed {seed} step {step} after {log:?}\n{}\nfiles: {now:#?}",
                    difference(&got, &want)
                ));
                break;
            }
        }
    }
    eprintln!(
        "compared {compared} incremental states, {} failing sequences",
        failures.len()
    );
    failures
}

#[test]
fn randomized_incremental_matches_fresh() {
    let failures = sequences(false);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn randomized_naming_packages_matches_fresh() {
    let failures = sequences(true);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// With PAIR_SEED set: the first pair of states k -> last of that seed
/// where a session analysed at k and edited to last differs from fresh.
#[test]
fn pairs_for_seed() {
    let Some(seed) = std::env::var("PAIR_SEED").ok().and_then(|s| s.parse().ok()) else {
        return;
    };
    let steps = env("FUZZ_STEPS", STEPS) as usize;
    let mut r = Rng::new(seed, env("PAIR_WIDE", 0) == 1);
    let mut m = initial(&mut r);
    let mut states: Vec<Texts> = vec![render(&m)];
    for _ in 0..steps {
        let _ = edit(&mut r, &mut m);
        let _ = r.chance(4);
        states.push(render(&m));
    }
    for last in 1..states.len() {
        for k in (0..last).rev() {
            let mut s = Session::default();
            apply(&mut s, &[], &states[k]);
            let _ = snapshot(&s);
            apply(&mut s, &states[k], &states[last]);
            if snapshot(&s) != fresh(&states[last]) {
                panic!(
                    "states {k} -> {last} diverge\nbefore {:#?}\nafter {:#?}",
                    states[k], states[last]
                );
            }
        }
    }
}

/// A session analysed at `before` and edited to `after` reports what a
/// fresh session over `after` does.
fn edited_matches_fresh(before: &Texts, after: &Texts) {
    let mut s = Session::default();
    apply(&mut s, &[], before);
    let _ = snapshot(&s);
    apply(&mut s, before, after);
    let (got, want) = (snapshot(&s), fresh(after));
    assert!(cycle_free(&got) && cycle_free(&want), "{want}");
    assert_eq!(got, want);
}

fn files(f0: &str, rest: &[(&str, &str)]) -> Texts {
    let mut out = vec![Some(("work".to_owned(), f0.to_owned()))];
    out.extend(
        rest.iter()
            .map(|(lib, text)| Some(((*lib).to_owned(), (*text).to_owned()))),
    );
    out
}

/// A client that adds `use` clauses for `uses` after a first analysis.
fn client(uses: &str) -> String {
    format!(
        "{uses}use work.nope.all;\nentity e is end entity;\narchitecture a of e is\n  function g(x : bit) return bit is begin return x; end function;\n  subtype t is natural;\n  signal sig : integer;\nbegin\n  sig <= g;\nend architecture;\n"
    )
}

/// The defect report's two states: a package that names itself in its own
/// context clause, and declares an alias and a function of one name, is
/// used by a client after a first analysis.
#[test]
fn use_clause_added_after_analysis_matches_fresh() {
    let p2 = "library lib2; library ieee;\nuse work.p2.m;\npackage p2 is\n  subtype x is bit;\n  type t;\n  type t_ptr is access t;\n  type t is record v : integer; end record;\n  alias g is a2;\n  function g(x : t) return t;\nend package;\npackage body p2 is\n  function g(x : t) return t is begin return x; end function;\nend package body;\n";
    let lib = "library lib2; library ieee;\n";
    let before = files(&client(lib), &[("lib2", p2), ("lib2", "")]);
    let after = files(
        &client(&format!("{lib}use lib2.p2.all;\n")),
        &[("lib2", p2), ("lib2", "")],
    );
    edited_matches_fresh(&before, &after);
    // The function `g` of `p2` is not made visible beside the alias of
    // the same name (LRM 12.4 c), and `bit` resolves in `p2`.
    let mut s = Session::default();
    apply(&mut s, &[], &after);
    let bind = dump::bind(&s.resolve(false), None, true);
    assert!(
        bind.contains("240..241 g -> work.e(a).g@function\n"),
        "{bind}"
    );
    assert!(
        bind.contains("72..75 bit -> std.standard.bit@type\n"),
        "{bind}"
    );
}

/// Two packages whose context clauses name each other.
#[test]
fn context_clauses_naming_each_other_match_fresh() {
    let pa = "use work.pb.m;\npackage pa is\n  alias g is a2;\n  function g(x : bit) return bit;\n  constant n : integer := 0;\nend package;\n";
    let pb = "use work.pa.n;\npackage pb is\n  alias h is n;\n  constant m : integer := 0;\nend package;\n";
    let before = files(&client(""), &[("work", pa), ("work", pb)]);
    let after = files(
        &client("use work.pa.all;\nuse work.pb.all;\n"),
        &[("work", pa), ("work", pb)],
    );
    edited_matches_fresh(&before, &after);
}

/// A package using itself in its declarative part.
#[test]
fn package_using_itself_matches_fresh() {
    let pa = "package pa is\n  use work.pa.all;\n  alias g is n;\n  function g(x : bit) return bit;\n  type n is (r, s);\nend package;\n";
    let pb = "package pb is\n  constant k : integer := 0;\nend package;\n";
    let before = files(&client(""), &[("work", pa), ("work", pb)]);
    let after = files(
        &client("use work.pa.all;\nuse work.pb.all;\n"),
        &[("work", pa), ("work", pb)],
    );
    edited_matches_fresh(&before, &after);
}

/// Two packages whose aliases name each other through their library: the
/// mutual dependence is reported once (DT0211), and the alias that names a
/// package on the cycle denotes nothing, so the subprogram it is a homograph
/// of is not reported as hidden by it (DT0214).
#[test]
fn aliases_naming_each_other_match_fresh() {
    let pa = "package pa is\n  alias g is work.pb.m;\n  function g(x : bit) return bit;\n  type n is (r, s);\nend package;\n";
    let pb = "package pb is\n  alias m is work.pa.n;\n  constant k : integer := 0;\nend package;\n";
    let before = files(&client(""), &[("work", pa), ("work", pb)]);
    let after = files(
        &client("use work.pa.all;\nuse work.pb.all;\n"),
        &[("work", pa), ("work", pb)],
    );
    edited_matches_fresh(&before, &after);
    let before = files(&client("use work.pa.all;\n"), &[("work", pa), ("work", pb)]);
    edited_matches_fresh(&before, &after);
    let mut s = Session::default();
    apply(&mut s, &[], &after);
    let codes: Vec<_> = s.resolve(false).diagnostics.iter().map(|d| d.1.code).collect();
    assert_eq!(
        codes.iter().filter(|c| **c == "DT0211").count(),
        1,
        "{codes:?}"
    );
    assert!(!codes.contains(&"DT0214"), "{codes:?}");
}

/// The lit fixtures whose names, types, static classes or instances name
/// each other or themselves, by their names or a cycle diagnostic they
/// expect (DT0209, DT0210, DT0211), as texts in analysis order.
fn cycle_fixtures() -> Vec<(String, Texts)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let mut paths = Vec::new();
    common::edits::lit_fixtures(&root, &mut paths);
    paths.sort();
    paths
        .into_iter()
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            ["cycle", "circular", "each_other", "itself", "own_"]
                .iter()
                .any(|k| name.contains(k))
                || std::fs::read_to_string(p).is_ok_and(|t| {
                    ["DT0209", "DT0210", "DT0211"].iter().any(|c| t.contains(c))
                })
        })
        .filter_map(|p| {
            let parts = common::edits::fixture_parts(&std::fs::read_to_string(&p).unwrap());
            let texts: Texts = parts
                .into_iter()
                .map(|(_, lib, text)| Some((lib, text)))
                .collect();
            let name = p.strip_prefix(&root).unwrap().display().to_string();
            (!texts.is_empty()).then_some((name, texts))
        })
        .collect()
}

/// Whatever stage is asked first, and after any one file is removed and
/// given back, a fixture on a cycle reports what a fresh session does: the
/// recovery of each query cycle gives one answer whichever of its queries
/// is entered first or recomputed alone.
#[test]
fn cycle_fixtures_answer_alike_in_any_order() {
    let fixtures = cycle_fixtures();
    assert!(fixtures.len() >= 60, "{}", fixtures.len());
    for (name, texts) in &fixtures {
        let expected = fresh(texts);
        assert!(cycle_free(&expected), "{name}: a binding cycle");
        let mut s = Session::default();
        apply(&mut s, &[], texts);
        let _ = s.eval(false);
        let _ = s.statics();
        let _ = s.exprs(false, &[]);
        let _ = s.types(false, &[]);
        assert_eq!(snapshot(&s), expected, "{name}: stages asked last first");
        for i in 0..texts.len() {
            let mut without = texts.clone();
            without[i] = None;
            let mut s = Session::default();
            apply(&mut s, &[], texts);
            assert!(cycle_free(&snapshot(&s)), "{name}: a cycle recovery");
            apply(&mut s, texts, &without);
            let want = fresh(&without);
            assert!(cycle_free(&want), "{name}: file {i} removed: a cycle recovery");
            assert_eq!(snapshot(&s), want, "{name}: file {i} removed");
            apply(&mut s, &without, texts);
            assert_eq!(snapshot(&s), expected, "{name}: file {i} given back");
        }
    }
}

/// Procedures that call each other, in one architecture or across two
/// package bodies, and processes that call them in the given order.
fn recursion(calls: &[(&str, &[&str])], waits: &[&str], entries: &[&str]) -> Texts {
    let mut src = String::from(
        "entity e is end entity;\narchitecture x of e is\n  signal s : bit;\n  signal t : bit;\n",
    );
    for (p, _) in calls {
        src.push_str(&format!("  procedure {p};\n"));
    }
    for (p, callees) in calls {
        src.push_str(&format!("  procedure {p} is begin\n"));
        if waits.contains(p) {
            src.push_str("    wait for 1 ns;\n");
        }
        for c in *callees {
            src.push_str(&format!("    {c};\n"));
        }
        src.push_str("    null;\n  end procedure;\n");
    }
    src.push_str("begin\n");
    for (i, p) in entries.iter().enumerate() {
        src.push_str(&format!("  p{i} : process (s) begin {p}; end process;\n"));
    }
    src.push_str("end architecture;\n");
    files(&src, &[])
}

/// The procedure each wait report names for each procedure a process
/// calls.
fn waiting(texts: &Texts) -> std::collections::BTreeMap<String, String> {
    let mut s = Session::default();
    apply(&mut s, &[], texts);
    s.types(false, &[])
        .diagnostics
        .iter()
        .filter(|(_, d)| d.message.contains("contains a wait statement"))
        .map(|(_, d)| {
            let m = d.message.split(" contains").next().unwrap();
            let (p, by) = m.split_once(", through ").unwrap_or((m, ""));
            (p.to_owned(), by.to_owned())
        })
        .collect()
}

/// The summary of a procedure that calls others which call it back does not
/// depend on which of them is asked for first, nor on what the session held
/// before (LRM 4.3, 10.2).
#[test]
fn mutually_recursive_procedures_summarise_alike_in_any_order() {
    let calls: &[(&str, &[&str])] = &[("a", &["b", "d"]), ("b", &["a", "f"]), ("d", &[]), ("f", &[])];
    let one = recursion(calls, &["d", "f"], &["a", "b"]);
    let two = recursion(calls, &["d", "f"], &["b", "a"]);
    // `a` calls `b`, which calls `a`, already met, then `f`; `b` calls `a`,
    // which calls `b`, already met, then `d`.
    let want: std::collections::BTreeMap<_, _> = [("a", "f"), ("b", "d")]
        .map(|(p, by)| (format!("procedure {p}"), format!("procedure {by},")))
        .into();
    assert_eq!(waiting(&one), want);
    assert_eq!(waiting(&two), want);
    edited_matches_fresh(&two, &one);
    edited_matches_fresh(&one, &two);
}

/// Random call graphs: every order of the processes gives each procedure
/// the same report, and an edited session agrees with a fresh one.
#[test]
fn random_call_graphs_summarise_alike_in_any_order() {
    const NAMES: [&str; 7] = ["a", "b", "c", "d", "f", "g", "h"];
    let mut r = Rng::new(7, false);
    let mut recursive = 0;
    for _ in 0..40 {
        let mut graph = Vec::new();
        for p in NAMES {
            let callees: Vec<&str> = (0..r.below(4)).map(|_| NAMES[r.below(NAMES.len())]).collect();
            graph.push((p, callees));
        }
        let waits: Vec<&str> = NAMES.into_iter().filter(|_| r.chance(4)).collect();
        let view: Vec<(&str, &[&str])> = graph.iter().map(|(p, c)| (*p, c.as_slice())).collect();
        let forward = recursion(&view, &waits, &NAMES);
        let mut reversed = NAMES;
        reversed.reverse();
        let backward = recursion(&view, &waits, &reversed);
        let want = waiting(&forward);
        recursive += usize::from(!want.is_empty());
        assert_eq!(waiting(&backward), want, "{forward:#?}");
        edited_matches_fresh(&backward, &forward);
        // Another graph before the same one.
        let other = recursion(&view, &NAMES[..1], &reversed);
        edited_matches_fresh(&other, &forward);
    }
    assert!(recursive > 20, "{recursive} graphs with a report");
}

/// Procedures of two package bodies that call each other, whichever file
/// comes first and whichever is asked for first.
#[test]
fn recursion_across_package_bodies_matches_fresh() {
    let p = |n: &str, other: &str, leaf: &str| {
        format!(
            "package {n} is\n  procedure r_{n};\nend package;\npackage body {n} is\n  procedure {leaf} is begin wait for 1 ns; end procedure;\n  procedure r_{n} is begin work.{other}.r_{other}; {leaf}; end procedure;\nend package body;\n"
        )
    };
    let user = |a: &str, b: &str| {
        format!(
            "entity e is end entity;\narchitecture x of e is\n  signal s : bit;\nbegin\n  p1 : process (s) begin work.{a}.r_{a}; end process;\n  p2 : process (s) begin work.{b}.r_{b}; end process;\nend architecture;\n"
        )
    };
    let (pa, pb) = (p("pa", "pb", "la"), p("pb", "pa", "lb"));
    let one = files(&user("pa", "pb"), &[("work", &pa), ("work", &pb)]);
    let two = files(&user("pb", "pa"), &[("work", &pa), ("work", &pb)]);
    let swapped = files(&user("pb", "pa"), &[("work", &pb), ("work", &pa)]);
    let want = waiting(&one);
    assert_eq!(want["procedure r_pa"], "procedure lb,");
    assert_eq!(want["procedure r_pb"], "procedure la,");
    assert_eq!(waiting(&two), want);
    assert_eq!(waiting(&swapped), want);
    edited_matches_fresh(&two, &one);
    edited_matches_fresh(&swapped, &one);
}

/// Two sessions with the same two files, made in one stack slot.
#[inline(never)]
fn statics_at_one_slot(p: &str, r: &str) -> (usize, String) {
    let mut s = Session::default();
    s.set_file(SourceId(0), "p.vhd", "work", p);
    s.set_file(SourceId(1), "r.vhd", "work", r);
    let at = &s as *const Session as usize;
    (at, format!("{:?}", s.statics()))
}

/// A session's static classes do not depend on the sessions that came
/// before it in the process, even one made at the same address that
/// reached the same revision (issue 214): memos kept outside the database
/// are told apart by the identity of the database.
#[test]
fn two_sessions_at_one_address_classify_alike() {
    let mut p = String::from("package p is\n  constant c0 : integer := 0;\n");
    for i in 1..300 {
        p.push_str(&format!("  constant c{i} : integer := c{} + 1;\n", i - 1));
    }
    p.push_str("end package;\n");
    let r = "package r is\n  constant x : integer := work.p.c299;\n  \
             subtype s is integer range 0 to x;\nend package;\n"
        .to_string();
    let (a1, first) = statics_at_one_slot(&p, &r);
    let (a2, second) = statics_at_one_slot(&p, &r);
    assert_eq!(a1, a2, "the sessions are not at one address");
    let fresh = std::thread::spawn(move || statics_at_one_slot(&p, &r).1)
        .join()
        .unwrap();
    assert_eq!(first, fresh);
    assert_eq!(second, fresh);
}
