//! `cargo xtask bench --self-test` measures a fake stage that holds 64 MiB
//! in child processes of xtask. These tests check the shape of its table
//! and JSON, never a timing.
use std::process::Command;

#[test]
fn self_test_reports_the_fake_stage_as_table_and_json() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("bench-self-test.json");
    let _ = std::fs::remove_file(&path);
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["bench", "--self-test", "--json"])
        .arg(&path)
        .output()
        .expect("xtask runs");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("self-test: fake stage measured as expected"),
        "{stdout}"
    );
    let header: Vec<&str> = stdout
        .lines()
        .find(|l| l.starts_with("set "))
        .expect("table header")
        .split_whitespace()
        .collect();
    assert_eq!(
        header,
        [
            "set", "stage", "files", "lines", "min", "ms", "median", "ms", "max", "ms", "lines/s",
            "peak", "MiB", "diags"
        ]
    );

    let text = std::fs::read_to_string(&path).expect("JSON written");
    let json: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(json["runs"], 2);
    for key in ["os", "arch", "cpu", "hardware_threads", "rustc"] {
        assert!(json["machine"][key].is_string(), "{key}: {json}");
    }
    let stages = json["stages"].as_array().expect("stages");
    assert_eq!(stages.len(), 1);
    let row = &stages[0];
    assert_eq!(row["set"], "fake");
    assert_eq!(row["stage"], "fake");
    assert_eq!(row["files"], 1);
    assert_eq!(row["lines"], 2);
    assert_eq!(row["diagnostics"], 0);
    assert_eq!(row["seconds"].as_array().map(Vec::len), Some(2));
    for key in ["min", "median", "max", "lines_per_second"] {
        assert!(row[key].is_number(), "{key}: {row}");
    }
    let peaks = row["peak_rss_bytes"].as_array().expect("peaks");
    assert_eq!(peaks.len(), 2);
    if cfg!(any(target_os = "macos", target_os = "linux")) {
        for peak in peaks {
            assert!(peak.as_u64().is_some_and(|b| b >= 64 << 20), "{row}");
        }
    }
    assert!(json["incremental"].is_null());
}

#[test]
fn bench_rejects_unknown_options_and_stages() {
    for args in [
        &["bench", "--bogus"][..],
        &["bench", "typing"],
        &["bench", "--runs", "0"],
        &["bench-child", "fake"],
    ] {
        let status = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .output()
            .expect("xtask runs")
            .status;
        assert_eq!(status.code(), Some(2), "{args:?}");
    }
}
