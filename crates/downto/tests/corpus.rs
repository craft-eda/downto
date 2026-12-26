//! Checks every design of the reference-validated VHDL-2008 corpus.
//!
//! Each pipeline stage adds its own per-design check here as it becomes able to
//! process the corpus. The manifest loader lives in the `downto-testdata` crate.
mod common;

use common::corpus::{Design, corpus_dir, designs};
use downto::api::{Dependency, HirReport, IndexReport, Lookup, Session, StdLibraries, UnitKind};
use downto::{Source, SourceId, SyntaxKind, dump, lex, parse};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

fn vhdl_files(dir: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            vhdl_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            let relative = path.strip_prefix(corpus_dir()).unwrap();
            found.insert(relative.to_str().unwrap().replace('\\', "/"));
        }
    }
}

/// Whether `text` declares an entity or configuration named `unit`, by a
/// whitespace-token scan that ignores case.
fn declares(text: &str, unit: &str) -> bool {
    let words: Vec<String> = text
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect();
    let unit = unit.to_ascii_lowercase();
    words.windows(3).any(|w| {
        w[1] == unit
            && ((w[0] == "entity" && w[2] == "is") || (w[0] == "configuration" && w[2] == "of"))
    })
}

#[test]
fn manifest_is_complete_and_consistent() {
    let designs = designs();
    assert!(designs.len() >= 40, "only {} designs", designs.len());
    let mut names = BTreeSet::new();
    let mut listed = BTreeSet::new();
    for design in &designs {
        assert!(
            names.insert(design.name.as_str()),
            "duplicate design {}",
            design.name
        );
        assert!(!design.files.is_empty(), "{} has no files", design.name);
        assert!(!design.tops.is_empty(), "{} has no top", design.name);
        assert!(
            !design.tools.is_empty(),
            "{} has no reference tool",
            design.name
        );
        for file in &design.files {
            assert!(
                file.path.starts_with(&format!("{}/", design.name)),
                "{} lies outside its design directory",
                file.path
            );
            assert!(
                listed.insert(file.path.as_str()),
                "{} listed twice",
                file.path
            );
            assert!(
                !file.library.is_empty()
                    && file
                        .library
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_'),
                "bad library name for {}",
                file.path
            );
        }
        for top in &design.tops {
            assert!(
                design
                    .files_in(&top.library)
                    .any(|f| declares(&f.text, &top.unit)),
                "{}: no entity or configuration {} in library {}",
                design.name,
                top.unit,
                top.library
            );
            assert!(
                top.generics
                    .iter()
                    .all(|(n, v)| !n.is_empty() && !v.is_empty())
            );
        }
        // A pass line is reported by the design, and a design that reports
        // `<design>: PASS` has its runs check for it.
        let reports = |text: &str| {
            design
                .files
                .iter()
                .any(|f| f.text.contains(&format!("\"{text}\"")))
        };
        if let Some(pass) = &design.pass {
            assert!(reports(pass), "{}: no file reports \"{pass}\"", design.name);
        }
        let own = format!("{}: PASS", design.name);
        if reports(&own) {
            assert_eq!(
                design.pass.as_deref(),
                Some(own.as_str()),
                "{}: runs do not check \"{own}\"",
                design.name
            );
        }
    }
    assert!(
        designs.iter().any(|d| d.runs().next().is_some()),
        "no design is simulated"
    );
    let mut on_disk = BTreeSet::new();
    vhdl_files(&corpus_dir(), &mut on_disk);
    let listed: BTreeSet<String> = listed.into_iter().map(str::to_string).collect();
    assert_eq!(on_disk, listed, "corpus files and manifest differ");
}

#[test]
fn lexer_round_trips_every_file() {
    let mut failures = Vec::new();
    for (index, file) in designs().iter().flat_map(|d| &d.files).enumerate() {
        let id = SourceId(index as u32);
        let lexed = lex(Source {
            id,
            text: &file.text,
        });
        let mut end = 0;
        let mut rebuilt = String::with_capacity(file.text.len());
        for token in &lexed.tokens {
            if token.span.source != id
                || token.span.range.start != end
                || token.span.range.is_empty()
            {
                failures.push(format!(
                    "{}: bad token span {:?}",
                    file.path, token.span.range
                ));
                break;
            }
            end = token.span.range.end;
            rebuilt.push_str(&file.text[token.span.range.clone()]);
        }
        if rebuilt != file.text {
            failures.push(format!(
                "{}: tokens cover {end} of {} bytes",
                file.path,
                file.text.len()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn corpus_parses_cleanly_and_reprints() {
    let mut failures = Vec::new();
    let mut count = 0;
    for file in designs().iter().flat_map(|d| &d.files) {
        count += 1;
        let r = parse(Source {
            id: SourceId(0),
            text: &file.text,
        });
        if r.tree.text() != file.text {
            failures.push(format!("{}: reprint differs", file.path));
        }
        for d in &r.diagnostics {
            failures.push(format!(
                "{}:{:?}: {} {}",
                file.path, d.span.range, d.code, d.message
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{count} corpus files, {} problems:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Index a design with its files in the given order, against the bundled
/// STD and IEEE.
fn index(design: &Design, order: &[usize]) -> (Session, Arc<IndexReport>) {
    let mut session = Session::default();
    for (id, &i) in order.iter().enumerate() {
        let file = &design.files[i];
        session.set_file(
            SourceId(id as u32),
            &file.path,
            &file.library,
            file.text.as_str(),
        );
    }
    let report = session.units();
    (session, report)
}

/// Every design indexes without diagnostics, every top names an entity or a
/// configuration, every STD and IEEE reference resolves to a bundled unit,
/// and the manifest's analysis order respects every dependency the index
/// finds, as does the index's own order.
#[test]
fn corpus_units_index_cleanly() {
    let mut failures = Vec::new();
    let designs = designs();
    for design in &designs {
        let natural: Vec<usize> = (0..design.files.len()).collect();
        let (session, report) = index(design, &natural);
        for (path, d) in &report.diagnostics {
            failures.push(format!(
                "{}: {path}:{:?}: {} {}",
                design.name, d.span.range, d.code, d.message
            ));
        }
        if !report.external.is_empty() {
            failures.push(format!("{}: external {:?}", design.name, report.external));
        }
        for unit in &report.units {
            let standard = unit.implicit.as_ref().map(ToString::to_string);
            let wanted = (unit.id.kind != UnitKind::Context).then_some("std.standard");
            if standard.as_deref() != wanted {
                failures.push(format!("{}: {} implies {standard:?}", design.name, unit.id));
            }
            for dep in unit.deps.iter().chain(&unit.implicit) {
                let Dependency::Unit(id) = dep else {
                    failures.push(format!("{}: {} needs {dep}", design.name, unit.id));
                    continue;
                };
                let standard = matches!(id.library.as_str(), "std" | "ieee");
                if standard && !report.bundled.contains(id) {
                    failures.push(format!("{}: {id} is not bundled", design.name));
                }
            }
        }
        for top in &design.tops {
            match session.lookup(&top.library, &top.unit) {
                Lookup::Found(id)
                    if matches!(id.kind, UnitKind::Entity | UnitKind::Configuration) => {}
                other => failures.push(format!(
                    "{}: top {}.{} is {other:?}",
                    design.name, top.library, top.unit
                )),
            }
        }
        // Manifest position of each unit: file index, then offset.
        let position = |i: usize| (report.units[i].file.0, report.units[i].range.start);
        let mut rank = vec![0; report.units.len()];
        for (r, &i) in report.order.iter().enumerate() {
            rank[i] = r;
        }
        for (u, unit) in report.units.iter().enumerate() {
            for dep in &unit.deps {
                let Dependency::Unit(id) = dep else { continue };
                for (d, _) in report.units.iter().enumerate().filter(|(_, x)| x.id == *id) {
                    if position(d) >= position(u) {
                        failures.push(format!(
                            "{}: manifest analyses {} before its dependency {id}",
                            design.name, unit.id
                        ));
                    }
                    if rank[d] >= rank[u] {
                        failures.push(format!(
                            "{}: order puts {} before its dependency {id}",
                            design.name, unit.id
                        ));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} designs, {} problems:\n{}",
        designs.len(),
        failures.len(),
        failures.join("\n")
    );
}

/// A deterministic permutation of `0..n` for each seed.
fn permutation(n: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut state = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    for i in (1..n).rev() {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        order.swap(i, (state >> 33) as usize % (i + 1));
    }
    order
}

/// Permuting the source order of any corpus design leaves the dump unchanged.
#[test]
fn corpus_units_dump_ignores_file_order() {
    let mut failures = Vec::new();
    for design in &designs() {
        let n = design.files.len();
        let natural: Vec<usize> = (0..n).collect();
        let expected = dump::units(&index(design, &natural).1);
        let mut orders = vec![natural.iter().rev().copied().collect::<Vec<_>>()];
        orders.extend((1..=3).map(|seed| permutation(n, seed)));
        for order in orders {
            if dump::units(&index(design, &order).1) != expected {
                failures.push(format!("{}: dump differs for order {order:?}", design.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Lower a design with its files in the given order, against the bundled
/// STD and IEEE (the session default) and assuming no external libraries.
fn lower(design: &Design, order: &[usize]) -> HirReport {
    let mut session = Session::default();
    for (id, &i) in order.iter().enumerate() {
        let file = &design.files[i];
        session.set_file(
            SourceId(id as u32),
            &file.path,
            &file.library,
            file.text.as_str(),
        );
    }
    assert!(
        session.units().external.is_empty(),
        "{}: libraries outside the project",
        design.name
    );
    session.hir()
}

/// The bundled STD and IEEE sources, supplied as host files with the
/// bundled libraries off, lower to HIR without diagnostics.
#[test]
fn bundled_libraries_lower_cleanly() {
    let mut session = Session::default();
    session.set_std(StdLibraries::None);
    let sources = downto_stdlib::std_2008()
        .iter()
        .chain(downto_stdlib::ieee_2008())
        .chain(downto_stdlib::ieee_contexts_2008());
    for (id, source) in sources.enumerate() {
        session.set_file(
            SourceId(id as u32),
            source.path,
            source.library,
            source.text,
        );
    }
    let report = session.hir();
    assert!(report.units.len() > 20, "{} units", report.units.len());
    assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
}

/// Every unit of every design lowers to HIR without diagnostics.
#[test]
fn corpus_lowers_cleanly() {
    let mut failures = Vec::new();
    let mut units = 0;
    let designs = designs();
    for design in &designs {
        let natural: Vec<usize> = (0..design.files.len()).collect();
        let report = lower(design, &natural);
        units += report.units.len();
        for (path, d) in &report.diagnostics {
            failures.push(format!(
                "{}: {path}:{:?}: {} {}",
                design.name, d.span.range, d.code, d.message
            ));
        }
    }
    assert!(units > 0);
    assert!(
        failures.is_empty(),
        "{} designs, {} problems:\n{}",
        designs.len(),
        failures.len(),
        failures.join("\n")
    );
}

/// Permuting the source order of any corpus design leaves the HIR dump,
/// bodies included, unchanged.
#[test]
fn corpus_hir_dump_ignores_file_order() {
    let mut failures = Vec::new();
    for design in &designs() {
        let n = design.files.len();
        let natural: Vec<usize> = (0..n).collect();
        let expected = dump::hir(&lower(design, &natural), None, true);
        let mut orders = vec![natural.iter().rev().copied().collect::<Vec<_>>()];
        orders.extend((1..=3).map(|seed| permutation(n, seed)));
        for order in orders {
            if dump::hir(&lower(design, &order), None, true) != expected {
                failures.push(format!("{}: dump differs for order {order:?}", design.name));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Construct coverage of the corpus: how often each syntax node kind,
/// reserved word, compound delimiter and attribute designator occurs, plus
/// the design, file and line totals. Prints one `group name count` line per
/// construct; run with `--ignored --nocapture` to measure which constructs
/// the corpus exercises thinly.
#[test]
#[ignore = "prints a measurement; asserts nothing beyond a parse"]
fn construct_coverage() {
    use downto::Kind;
    use std::collections::BTreeMap;
    let designs = designs();
    let mut counts: BTreeMap<(&str, String), usize> = BTreeMap::new();
    let mut bump =
        |group: &'static str, name: String| *counts.entry((group, name)).or_default() += 1;
    let (mut files, mut lines) = (0, 0);
    for file in designs.iter().flat_map(|d| &d.files) {
        files += 1;
        lines += file.text.lines().count();
        let tree = parse(Source {
            id: SourceId(0),
            text: &file.text,
        })
        .tree;
        for node in tree.descendants() {
            bump("node", format!("{:?}", node.kind()));
        }
        let tokens: Vec<_> = tree.significant_tokens().collect();
        for (i, token) in tokens.iter().enumerate() {
            let kind = token.kind();
            if let Some(word) = kind.keyword_text() {
                bump("keyword", word.to_string());
            } else if matches!(
                kind,
                Kind::Condition
                    | Kind::MatchEqual
                    | Kind::MatchNotEqual
                    | Kind::MatchLess
                    | Kind::MatchLessEqual
                    | Kind::MatchGreater
                    | Kind::MatchGreaterEqual
                    | Kind::Box
                    | Kind::Question
                    | Kind::DoubleLess
                    | Kind::BitStringLiteral
                    | Kind::BasedLiteral
                    | Kind::ExtendedIdentifier
            ) {
                bump("token", format!("{kind:?}"));
            }
            let after_tick = i > 0 && tokens[i - 1].kind() == Kind::Tick;
            if after_tick && token.parent().kind() == SyntaxKind::AttributeName {
                bump("attribute", token.text().to_ascii_lowercase());
            }
        }
    }
    println!("total designs {}", designs.len());
    println!("total files {files}");
    println!("total lines {lines}");
    for ((group, name), count) in counts {
        println!("{group} {name} {count}");
    }
}
