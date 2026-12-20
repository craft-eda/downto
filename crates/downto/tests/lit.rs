//! One test per stage. Each runs every `tests/lit/<stage>/**/*.vhd` fixture
//! through the built binary and reports all failures together.
use craft_lit::Tool;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "vhd") {
            out.push(path);
        }
    }
}

fn run_stage(stage: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let dir = root.join(stage);
    let mut fixtures = Vec::new();
    collect(&dir, &mut fixtures);
    fixtures.sort();
    assert!(
        !fixtures.is_empty(),
        "no fixtures found for stage {stage} in {}",
        dir.display()
    );
    let registration = format!("downto:{stage}");
    let tool = Path::new(env!("CARGO_BIN_EXE_downto"));
    let mut failures = String::new();
    let mut count = 0;
    for path in &fixtures {
        let text = std::fs::read_to_string(path).unwrap();
        if let Err(error) = craft_lit::run(&registration, Tool::External(tool), &text) {
            count += 1;
            let name = path.strip_prefix(&root).unwrap().display();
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

stages!(lex, parse, check);
