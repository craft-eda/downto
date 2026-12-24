//! Packages that reach each other through instances, interface packages,
//! aliases and headers, generated from a few kinds of member. A chain of
//! members that ends at an instance is legal, and what its names denote is
//! known; the same chain closed to a ring needs itself, and must end in an
//! error in every stage.
mod common;

use common::lsp::{self, Client};
use common::pool;
use common::session::Reused;
use downto::api::{ElabRequest, Severity};
use downto::base::Diagnostic;
use downto::serve::{Config, Server};
use serde_json::json;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The stack of the thread that analyses a design, a quarter of what the
/// main thread of a process usually has.
const STACK: usize = 2 << 20;

const HEAD: &str = "entity c is end entity;
architecture x of c is begin end architecture;
entity oth is end entity;
architecture x of oth is begin end architecture;
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
  component c is end component;
end package;
package i1 is new work.gp generic map (k => 1);
package galias is
  generic (package ip is new work.gp generic map (<>));
  alias pa is ip;
end package;
package gcomp is
  generic (package ip is new work.gp generic map (<>));
  alias a is ip.c;
end package;
package gnest is
  generic (package op is new work.gp generic map (<>));
  package j is new work.galias generic map (ip => op);
  alias pj is j.pa;
end package;
package ghead is
  generic (package op is new work.gp generic map (<>));
  package h is
    generic (package iq is new work.gp generic map (<>));
    generic map (iq => op);
    alias pb is iq;
    alias a is iq.c;
  end package;
  alias pb is h.pb;
end package;
";

/// How a member is named by the next one, and whether that names a
/// component rather than a package.
type Name = (&'static str, bool);

/// The members: how each declares the package `$q` from the package or
/// component `$r`, and the names it gives.
const KINDS: &[(&str, &[Name])] = &[
    (
        "package $q is new work.galias generic map (ip => $r);\n",
        &[(".pa", false)],
    ),
    (
        "package $q is new work.gcomp generic map ($r);\n",
        &[(".a", true)],
    ),
    (
        "package $q is new work.gnest generic map (op => $r);\n",
        &[(".j.pa", false), (".pj", false)],
    ),
    (
        "package $q is new work.ghead generic map (op => $r);\n",
        &[(".h.pb", false), (".pb", false), (".h.a", true)],
    ),
    (
        "package $q is\n  generic (package ip is new work.gp generic map (<>));\n  \
         generic map (ip => $r);\n  alias pa is ip;\n  alias a is ip.c;\nend package;\n",
        &[(".pa", false), (".a", true)],
    ),
    ("package $q is\n  alias pa is $r;\nend package;\n", &[(".pa", false)]),
    (
        "package $q is\n  package i is new work.galias generic map (ip => $r);\n  \
         alias pa is i.pa;\nend package;\n",
        &[(".i.pa", false), (".pa", false)],
    ),
    (
        "package $q is\n  use $r.all;\n  alias a is c;\nend package;\n",
        &[(".a", true)],
    ),
    // An instance of its own, whose component is no other's.
    ("package $q is new work.gp generic map (k => $r.n);\n", &[("", false)]),
];
const OWN_INSTANCE: usize = 8;
const USES_NEXT: Step = (7, 0);

#[derive(Debug, Clone, Copy)]
enum Place {
    /// Each member is a library unit, named through its library.
    Library,
    /// Each member is a library unit, named by its simple name: its own, or
    /// one that a use clause for all units of the library makes visible.
    LibraryUseAll,
    /// The same with a use clause for the next member alone.
    LibraryUseOne,
    /// The members stand in one package, and name each other as it does.
    Package,
    /// The members stand in one package, and name each other through it.
    PackageByLibrary,
    /// The members stand in the architecture.
    Local,
}

/// A step: a kind of member and which of its names the member before it
/// takes.
type Step = (usize, usize);

fn steps() -> Vec<Step> {
    KINDS
        .iter()
        .enumerate()
        .flat_map(|(k, (_, names))| (0..names.len()).map(move |n| (k, n)))
        .collect()
}

/// Every sequence of `len` steps.
fn sequences(len: usize) -> Vec<Vec<Step>> {
    let mut out: Vec<Vec<Step>> = vec![Vec::new()];
    for _ in 0..len {
        out = out
            .iter()
            .flat_map(|s| {
                steps().into_iter().map(|t| {
                    let mut s = s.clone();
                    s.push(t);
                    s
                })
            })
            .collect();
    }
    out
}

/// The design of the members `ring`, where each names the next and the last
/// one names `end`, or the first if there is none, and a top that reads
/// each of their names. Also the instances of the top, and whether each is
/// of the component of `work.i1`.
fn design(ring: &[Step], place: Place, end: Option<&str>) -> (String, Vec<(String, bool)>) {
    let inside = |i: usize| match place {
        Place::Library => format!("work.q{i}"),
        Place::PackageByLibrary => format!("work.w.q{i}"),
        Place::LibraryUseAll | Place::LibraryUseOne | Place::Package | Place::Local => format!("q{i}"),
    };
    let mut members = String::new();
    for (i, &(kind, _)) in ring.iter().enumerate().rev() {
        let next = match (ring.get(i + 1), end) {
            (Some(&(k, n)), _) => format!("{}{}", inside(i + 1), KINDS[k].1[n].0),
            (None, Some(end)) => end.to_owned(),
            (None, None) => format!("{}{}", inside(0), KINDS[ring[0].0].1[ring[0].1].0),
        };
        match place {
            Place::LibraryUseAll => members += "use work.all;\n",
            // A member's own name needs no use clause.
            Place::LibraryUseOne if i + 1 < ring.len() => members += &format!("use work.q{};\n", i + 1),
            Place::LibraryUseOne if end.is_none() && i > 0 => members += "use work.q0;\n",
            _ => {}
        }
        members += &KINDS[kind].0.replace("$q", &format!("q{i}")).replace("$r", &next);
    }
    let (before, local) = match place {
        Place::Library | Place::LibraryUseAll | Place::LibraryUseOne => (members, String::new()),
        Place::Package | Place::PackageByLibrary => {
            (format!("package w is\n{members}end package;\n"), String::new())
        }
        Place::Local => (String::new(), members),
    };
    let mut src = format!(
        "{HEAD}{before}entity top is end entity;\narchitecture a of top is\n{local}  \
         for all : work.i1.c use entity work.oth(x);\n"
    );
    let (mut body, mut instances) = (String::new(), Vec::new());
    for (i, &(kind, _)) in ring.iter().enumerate() {
        let of_i1 = ring[i..].iter().all(|s| s.0 != OWN_INSTANCE);
        for (n, &(name, component)) in KINDS[kind].1.iter().enumerate() {
            let q = match place {
                Place::Library | Place::LibraryUseAll | Place::LibraryUseOne => format!("work.q{i}{name}"),
                Place::Package | Place::PackageByLibrary => format!("work.w.q{i}{name}"),
                Place::Local => format!("q{i}{name}"),
            };
            let label = format!("u{i}_{n}");
            if component {
                body += &format!("  {label} : {q};\n");
            } else {
                src += &format!(
                    "  signal s{i}_{n} : {q}.t := {q}.hi;\n  signal v{i}_{n} : bit_vector(1 to {q}.n);\n"
                );
                body += &format!("  {label} : {q}.c;\n");
            }
            instances.push((label, of_i1));
        }
    }
    src += &format!("begin\n{body}end architecture;\n");
    (src, instances)
}

/// Run `work` on a stack of [`STACK`] bytes, which must take less than 20
/// seconds.
fn on_small_stack<T: Send>(what: &str, work: impl FnOnce() -> T + Send) -> T {
    let start = Instant::now();
    let out = std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(s, work)
            .unwrap()
            .join()
            .unwrap_or_else(|e| std::panic::resume_unwind(e))
    });
    assert!(start.elapsed() < Duration::from_secs(20), "{what}");
    out
}

/// The codes and messages of the errors.
fn errors(diagnostics: &[(Arc<str>, Diagnostic)]) -> Vec<String> {
    diagnostics
        .iter()
        .filter(|(_, d)| d.severity == Severity::Error)
        .map(|(_, d)| format!("{}: {}", d.code, d.message))
        .collect()
}

/// The errors of every stage on `src`, and the text of `downto elab`.
fn stages(session: &mut Reused, src: &str, strict: bool) -> ([Vec<String>; 6], String) {
    let s = session.load(&[("t.vhd", "work", src)]);
    s.set_strict(strict);
    let bind = errors(&s.resolve(false).diagnostics);
    let types = errors(&s.types(false, &[]).diagnostics);
    let exprs = errors(&s.exprs(false, &[]).types.diagnostics);
    let statics = errors(&s.statics().types.diagnostics);
    let eval = errors(&s.eval(false).exprs.types.diagnostics);
    let report = s.elab(&ElabRequest::new("work", "top"));
    let (elab, text) = match &report {
        Ok(r) => (errors(&r.diagnostics), downto::dump::elab(r)),
        Err(e) => (vec![e.clone()], String::new()),
    };
    ([bind, types, exprs, statics, eval, elab], text)
}

/// Closed rings of one and two members, in every combination of kinds and
/// names and in every place, and a sample of those of three members, end in
/// every stage with an error, in both modes: DT0211 where the members are
/// library units that depend on themselves (LRM 13.5). So does a language
/// server in which one is typed after the other. Debug builds take a smaller
/// sample of all but the rings of one member.
#[test]
fn packages_that_need_themselves_end_in_an_error() {
    let mut rings: Vec<(Vec<Step>, Place)> = Vec::new();
    for len in 1..=3 {
        for place in [
            Place::Library,
            Place::LibraryUseAll,
            Place::LibraryUseOne,
            Place::Package,
            Place::PackageByLibrary,
            Place::Local,
        ] {

            let stride = match (len, cfg!(debug_assertions)) {
                (1, _) | (2, false) => 1,
                (2, true) => 23,
                (_, false) => 11,
                (_, true) => 613,
            };
            rings.extend(sequences(len).into_iter().step_by(stride).map(|r| (r, place)));
        }
    }
    let count = rings.len();
    pool::map(
        &rings,
        |(ring, place)| format!("{place:?} {ring:?}"),
        || (Reused::new(), None::<(Server, Client)>),
        |(session, server), (ring, place)| {
            let (src, _) = design(ring, *place, None);
            let what = format!("{place:?} {ring:?}");
            on_small_stack(&what, || {
                for strict in [false, true] {
                    let (all, _) = stages(session, &src, strict);
                    for (stage, errors) in all.iter().enumerate() {
                        let expected = match place {
                            // A use clause that names its own package names
                            // a declaration not yet made.
                            Place::Library if ring.as_slice() != [USES_NEXT] => {
                                errors.iter().any(|e| e.starts_with("DT0211"))
                            }
                            // Its own simple name denotes the unit without
                            // a dependence; what is selected from it is not
                            // declared yet.
                            Place::LibraryUseAll | Place::LibraryUseOne if ring.len() > 1 => {
                                errors.iter().any(|e| e.starts_with("DT0211"))
                            }
                            _ => !errors.is_empty(),
                        };
                        assert!(expected, "stage {stage}, strict {strict}: {errors:?}\n{src}");
                    }
                }
            });
            on_small_stack(&what, || {
                let first = server.is_none();
                let (server, client) = server.get_or_insert_with(|| {
                    let mut client = Client::default();
                    client.initialize(json!({}));
                    (Server::new(Config::default()), client)
                });
                if first {
                    client.open("t.vhd", &src);
                } else {
                    client.replace("t.vhd", &src);
                }
                client.send(json!({"id":"refs","method":"textDocument/references","params":{"textDocument":{"uri":lsp::uri("t.vhd")},"position":{"line":10,"character":8},"context":{"includeDeclaration":true}}}));
                let mut out = Vec::new();
                for msg in lsp::frames(&std::mem::take(&mut client.input)) {
                    server.handle(Ok(msg), &mut out).unwrap();
                }
                server.publish(&mut out).unwrap();
                let published = String::from_utf8_lossy(&out).contains("\"severity\":1");
                assert!(published, "the server publishes no error\n{src}");
            });
        },
    );
    println!("{count} rings");
    assert!(count >= if cfg!(debug_assertions) { 100 } else { 2000 }, "{count}");
}

/// A chain of one to three members that ends at an instance is legal, and
/// each component named through it is the one of that instance (LRM 4.7,
/// 4.9, 6.5.5, 6.6.1): the configuration specification for it applies (LRM
/// 7.3.1), and does not where the chain passes another instance.
#[test]
fn components_through_chains_of_packages_are_those_of_the_instance() {
    let mut chains: Vec<(Vec<Step>, Place)> = Vec::new();
    for len in 1..=3 {
        // A generic map associates an interface package with a package, not
        // with a component.
        let legal: Vec<_> = sequences(len)
            .into_iter()
            .filter(|c| c.iter().enumerate().all(|(i, &(k, n))| {
                // The name taken of the first member does not matter.
                if i == 0 { n == 0 } else { !KINDS[k].1[n].1 }
            }))
            .collect();
        let stride = match (len, cfg!(debug_assertions)) {
            (2, true) => 5,
            (3, true) => 67,
            (3, false) => 7,
            _ => 1,
        };
        for place in [
            Place::Library,
            Place::LibraryUseAll,
            Place::LibraryUseOne,
            Place::Package,
            Place::Local,
        ] {
            // With every unit of the library visible, the entity `c` and
            // the component `c` that a member uses hide each other.
            let legal = legal.iter().filter(|c| {
                !matches!(place, Place::LibraryUseAll) || c.iter().all(|s| *s != USES_NEXT)
            });
            chains.extend(legal.step_by(stride).map(|c| (c.clone(), place)));
        }
    }
    let checked: usize = pool::map(
        &chains,
        |(chain, place)| format!("{place:?} {chain:?}"),
        Reused::new,
        |session, (chain, place)| {
            let (src, instances) = design(chain, *place, Some("work.i1"));
            for strict in [false, true] {
                let (all, text) = stages(session, &src, strict);
                assert!(all.iter().all(|e| e.is_empty()), "{all:?}\n{src}");
                for (label, of_i1) in &instances {
                    let entity = if *of_i1 { "oth" } else { "c" };
                    let line = format!("  {label}: work.{entity}(x) [component c]\n");
                    assert!(text.contains(&line), "{line}{text}\n{src}");
                }
            }
            instances.len()
        },
    )
    .into_iter()
    .sum();
    println!("{} chains, {checked} instances", chains.len());
    assert!(chains.len() >= 100, "{}", chains.len());
}
