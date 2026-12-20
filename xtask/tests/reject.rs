//! `cargo xtask reject --self-test` runs the reject check against fake
//! tools: a crash, an acceptance and a rejection for the wrong reason must
//! each fail a case.
use std::process::Command;

#[test]
fn reject_check_fails_crashes_and_wrong_reasons() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["reject", "--self-test"])
        .output()
        .expect("xtask runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for case in [
        "good PASS",
        "nvc-accepts FAIL",
        "nvc-bug FAIL",
        "ghdl-signal FAIL",
        "wrong-reason FAIL",
    ] {
        assert!(
            stdout.contains(&format!("self-test: {case} as expected")),
            "{stdout}"
        );
    }
}

#[test]
fn unknown_commands_and_options_exit_2() {
    for args in [&["frobnicate"][..], &["fetch-ieee", "--bogus"], &[]] {
        let status = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .output()
            .expect("xtask runs")
            .status;
        assert_eq!(status.code(), Some(2), "{args:?}");
    }
}
