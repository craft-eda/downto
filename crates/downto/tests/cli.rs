use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_downto"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

#[test]
fn fixture_token_spans() {
    let args = ["lex", "tests/fixtures/entity.vhd"];
    let out = cli(&args);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    assert_eq!(out.stdout, cli(&args).stdout);
    let stdout = String::from_utf8(out.stdout).unwrap();
    let mut lines = stdout.lines();
    let checks = include_str!("fixtures/entity.vhd")
        .lines()
        .filter_map(|s| s.strip_prefix("-- CHECK: "))
        .collect::<Vec<_>>();
    assert_eq!(checks.len(), 6);
    for expected in checks {
        assert!(
            lines.any(|line| line == expected),
            "missing {expected} in {stdout}"
        );
    }
    assert!(stdout.contains("6..7 Whitespace\n"));
    assert!(stdout.lines().any(|line| line.ends_with(" Comment")));
}

#[test]
fn unsupported_recovers_with_byte_offsets() {
    let out = cli(&["lex", "tests/fixtures/recover.vhd"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        out.stdout
            .starts_with("0..3 Invalid €\n3..4 Whitespace\n4..10 Entity entity\n".as_bytes())
    );
    assert!(
        out.stderr
            .starts_with(b"tests/fixtures/recover.vhd:0..3: error[DT0001]")
    );
}

#[test]
fn usage_and_io_are_distinct_from_source_errors() {
    for args in [
        &["lex"][..],
        &["lex", "tests/fixtures/no-such.vhd"],
        &["unknown", "tests/fixtures/entity.vhd"],
    ] {
        let out = cli(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
}

#[test]
fn parse_dump_is_stable() {
    let args = ["parse", "tests/fixtures/entity.vhd"];
    let out = cli(&args);
    assert!(out.status.success());
    assert_eq!(out.stdout, b"0..25 Entity cpu\n");
    assert_eq!(out.stdout, cli(&args).stdout);
    let bad = cli(&["parse", "tests/fixtures/broken.vhd"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.ends_with(b"Entity good\n"));
    assert!(
        String::from_utf8(bad.stderr)
            .unwrap()
            .contains("error[DT0101]")
    );
}

#[test]
fn parse_dump_lists_all_units() {
    let out = cli(&["parse", "tests/fixtures/units.vhd"]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        text.lines()
            .map(|l| l.split_once(' ').unwrap().1)
            .collect::<Vec<_>>(),
        [
            "Package Types",
            "PackageBody Types",
            "Entity Chip",
            "Architecture rtl of CHIP"
        ]
    );
}

#[test]
fn semantic_dump_shows_both_type_sites() {
    let args = ["check", "tests/fixtures/nominal.vhd"];
    let out = cli(&args);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let stderr = String::from_utf8(out.stderr).unwrap();
    let text = include_str!("fixtures/nominal.vhd");
    for check in text.lines().filter_map(|s| s.strip_prefix("-- CHECK: ")) {
        assert!(stdout.contains(check) || stderr.contains(check), "{check}");
    }
    for name in ["Bits", "Bytes"] {
        let start = text.find(name).unwrap();
        assert!(stderr.contains(&format!(":{}..{}: note:", start, start + name.len())));
    }
}

#[test]
fn semantic_dump_distinguishes_call_and_index() {
    let out = cli(&["check", "tests/fixtures/decisions.vhd"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains(" Index : T@"));
    assert!(lines[1].ends_with(" Call : integer"));
}

#[test]
fn nested_expression_dump() {
    let out = cli(&["check", "tests/fixtures/expressions.vhd"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].ends_with(" Call : integer"));
    assert!(lines[1].contains(" Conversion : Word@"));
    assert!(lines[2].ends_with(" Arithmetic : integer"));
}

/// Sources that are not valid UTF-8 are read as ISO 8859-1, the VHDL
/// character set, in every action; byte ranges refer to the decoded text.
#[test]
fn latin1_sources_are_decoded() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("latin1");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("e.vhd");
    // `entity Ärger is end; architecture a of ärger is begin end;` in ISO 8859-1.
    let mut bytes = b"entity \xC4rger is end;\n".to_vec();
    bytes.extend_from_slice(b"architecture a of \xE4rger is begin end;\n");
    std::fs::write(&path, &bytes).unwrap();
    let path = path.to_str().unwrap();
    let out = cli(&["units", path]);
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success(), "{stdout}");
    // `Ä` is two bytes once decoded, so the entity ends at 21, not 20.
    assert!(
        stdout.contains(&format!("\nwork.\u{e4}rger entity {path}:0..21\n")),
        "{stdout}"
    );
    assert!(stdout.contains("  arch a "), "{stdout}");
    let lexed = cli(&["lex", path]);
    assert!(lexed.status.success());
    assert!(
        String::from_utf8(lexed.stdout)
            .unwrap()
            .contains("7..13 Identifier \u{c4}rger")
    );
}

#[cfg(unix)]
#[test]
fn paths_need_not_be_utf8() {
    use std::os::unix::ffi::OsStrExt;
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("raw-path");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(std::ffi::OsStr::from_bytes(b"\xE9.vhd"));
    if std::fs::write(&path, "entity e is end;\n").is_err() {
        // The file system requires UTF-8 names; nothing to check.
        return;
    }
    for command in ["units", "parse"] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_downto"))
            .arg(command)
            .arg(&path)
            .output()
            .unwrap();
        assert!(out.status.success(), "{command}: {out:?}");
    }
}

/// `--strict` is an option only before `--`; after it, it names a file,
/// which does not exist here, so the action fails with status 2.
#[test]
fn strict_after_the_separator_is_a_file_name() {
    for action in ["units", "hir", "bind", "types", "exprs", "eval", "static"] {
        let out = cli(&[action, "--strict", "tests/fixtures/entity.vhd"]);
        assert_eq!(out.status.code(), Some(0), "{action}");
        let out = cli(&[action, "--", "--strict", "tests/fixtures/entity.vhd"]);
        assert_eq!(out.status.code(), Some(2), "{action}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("--strict"),
            "{action}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
