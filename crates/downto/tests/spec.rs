//! Consistency of docs/spec.md with itself.
use std::collections::BTreeMap;

/// Each diagnostic code has one row in the code tables of the
/// specification, the strict mode table included, so that a code means one
/// thing wherever it is reported.
#[test]
fn each_diagnostic_code_has_one_row_in_the_spec() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/spec.md");
    let spec = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut rows: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, line) in spec.lines().enumerate() {
        let Some(rest) = line.strip_prefix('|') else {
            continue;
        };
        let Some(cell) = rest.split('|').next().map(str::trim) else {
            continue;
        };
        let code = cell.strip_prefix("DT").is_some_and(|d| {
            d.len() == 4 && d.bytes().all(|b| b.is_ascii_digit())
        });
        if code {
            rows.entry(cell).or_default().push(i + 1);
        }
    }
    assert!(rows.len() > 100, "too few code rows found: {}", rows.len());
    let twice: Vec<String> = rows
        .iter()
        .filter(|(_, lines)| lines.len() > 1)
        .map(|(code, lines)| format!("{code} on lines {lines:?}"))
        .collect();
    assert!(
        twice.is_empty(),
        "codes with more than one row in docs/spec.md:\n{}",
        twice.join("\n")
    );
}
