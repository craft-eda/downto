//! One test per stage. Each runs every `tests/lit/<stage>/**/*.vhd` fixture
//! through the built binary and reports all failures together.
use craft_lit::Tool;
use downto_testdata::pool;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>, problems: &mut Vec<String>) {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            problems.push(format!("{}: {e}", dir.display()));
            return;
        }
    };
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            Err(e) => {
                problems.push(format!("{}: {e}", dir.display()));
                continue;
            }
        };
        if path.is_dir() {
            collect(&path, out, problems);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            out.push(path);
        } else {
            problems.push(format!("unexpected non-.vhd file {}", path.display()));
        }
    }
}

fn run_stage(stage: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let dir = root.join(stage);
    let mut fixtures = Vec::new();
    let mut problems = Vec::new();
    collect(&dir, &mut fixtures, &mut problems);
    fixtures.sort();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    assert!(
        !fixtures.is_empty(),
        "no fixtures found for stage {stage} in {}",
        dir.display()
    );
    let registration = format!("downto:{stage}");
    let tool = Path::new(env!("CARGO_BIN_EXE_downto"));
    let mut failures = String::new();
    let mut count = 0;
    let name = |path: &PathBuf| path.strip_prefix(&root).unwrap_or(path).display().to_string();
    let results = pool::map(&fixtures, name, || (), |_, path| {
        std::fs::read_to_string(path)
            .map_err(|e| format!("unreadable fixture: {e}"))
            .and_then(|text| craft_lit::run(&registration, Tool::External(tool), &text))
    });
    for (path, result) in fixtures.iter().zip(results) {
        let name = name(path);
        if let Err(error) = result {
            count += 1;
            writeln!(failures, "FAIL {name}: {error}").unwrap();
        }
    }
    assert!(
        failures.is_empty(),
        "{count} of {} {stage} fixtures failed\n{failures}",
        fixtures.len()
    );
}

macro_rules! stages {
    ($($stage:ident),* $(,)?) => {$(
        #[test]
        fn $stage() {
            run_stage(stringify!($stage));
        }
    )*};
}

stages!(
    lex, parse, tree, check, units, hir, bind, types, exprs, eval, elab
);

// `static` is a keyword, so its stage is spelled out.
#[test]
fn static_classes() {
    run_stage("static");
}
