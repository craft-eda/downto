//! The integration tests of downto, one module per stage or subject, in
//! one binary so that the test harness schedules them together. Run one
//! module with `cargo test --test suite MODULE::`, for example
//! `cargo test --test suite lit::parse` for the parse fixtures.

// Each module declares `mod common;`, a file of one `use` line that points
// back at `support`, so the helpers are compiled once for the binary.
#![allow(clippy::duplicate_mod)]

#[path = "common/support.rs"]
mod support;

macro_rules! modules {
    ($($module:ident = $file:literal),* $(,)?) => {
        $(
            #[path = $file]
            mod $module;
        )*
        /// The file of every module.
        const MODULES: &[&str] = &[$($file),*];
    };
}

modules!(
    access_design = "access_design.rs",
    attribute_subtypes = "attribute_subtypes.rs",
    binding = "binding.rs",
    block_subprograms = "block_subprograms.rs",
    cli = "cli.rs",
    constants = "constants.rs",
    corpus = "corpus.rs",
    design = "design.rs",
    design_json = "design_json.rs",
    elaboration = "elaboration.rs",
    evaluation = "evaluation.rs",
    expressions = "expressions.rs",
    generic_maps = "generic_maps.rs",
    hir = "hir.rs",
    hir_facts = "hir_facts.rs",
    hir_literals = "hir_literals.rs",
    hir_scopes = "hir_scopes.rs",
    incremental = "incremental.rs",
    instances = "instances.rs",
    intrinsics = "intrinsics.rs",
    layering = "layering.rs",
    lexer = "lexer.rs",
    lit = "lit.rs",
    lsp = "lsp.rs",
    navigation = "navigation.rs",
    nested_design = "nested_design.rs",
    nested_packages = "nested_packages.rs",
    nested_values = "nested_values.rs",
    nesting = "nesting.rs",
    operations = "operations.rs",
    overload_guard = "overload_guard.rs",
    overloads = "overloads.rs",
    parser = "parser.rs",
    port_maps = "port_maps.rs",
    reject = "reject.rs",
    resolve = "resolve.rs",
    rings = "rings.rs",
    runaway_instances = "runaway_instances.rs",
    scaling = "scaling.rs",
    serve = "serve.rs",
    self_instances = "self_instances.rs",
    session = "session.rs",
    spec = "spec.rs",
    stdlib = "stdlib.rs",
    strict = "strict.rs",
    syntax = "syntax.rs",
    types = "types.rs",
    typing = "typing.rs",
    universal_calls = "universal_calls.rs",
    word = "word.rs",
    work = "work.rs",
);

/// Test files that the package declares as binaries of their own, with the
/// reason in its manifest.
const OWN_BINARIES: &[&str] = &["bundled.rs", "bundled_reparse.rs", "index.rs"];

/// Every Rust file beside this one is a module of the suite or a binary of
/// its own: the package declares its test binaries explicitly, so a test
/// file in neither list would never run.
#[test]
fn every_test_file_runs() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<String> = std::fs::read_dir(root.join("tests"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".rs") && n != "suite.rs")
        .collect();
    files.sort();
    let mut listed: Vec<&str> = MODULES.iter().chain(OWN_BINARIES).copied().collect();
    listed.sort();
    assert_eq!(
        files, listed,
        "list each file of tests/ in tests/suite.rs as a module, or declare it as a test binary of its own"
    );
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    for file in OWN_BINARIES {
        let path = format!("path = \"tests/{file}\"");
        assert!(
            manifest.contains(&path),
            "Cargo.toml declares no test binary with {path}"
        );
    }
}
