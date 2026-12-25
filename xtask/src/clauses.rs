//! The clause coverage table `docs/clauses.tsv`, checked by
//! `cargo xtask report`.
//!
//! A row has five fields separated by tabs, `-` for an empty one: a clause
//! number of IEEE 1076-2008, a status, the issues that track its holes, its
//! evidence, and a description of the holes, or for a clause out of scope the
//! reason. Issues (`#12`) and evidence
//! are lists separated by single spaces. Evidence is a requirement ID of
//! `docs/spec.md` or the path of a fixture below `crates/downto/tests`.
use std::collections::BTreeSet;

/// The number of second-level clauses of clauses 1 to 24. A clause without
/// any, and each annex, is a row of its own.
const SUBCLAUSES: [u32; 24] = [
    3, 0, 4, 10, 7, 11, 4, 7, 5, 14, 8, 5, 5, 7, 11, 11, 4, 4, 18, 10, 3, 6, 35, 1,
];
const ANNEXES: [char; 10] = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J'];

const STATUSES: [&str; 4] = ["covered", "partial", "gap", "out-of-scope"];

/// Checks the table and returns its one-line summary, or every fault found,
/// one per line.
pub fn check(
    table: &str,
    requirements: &BTreeSet<String>,
    is_fixture: &dyn Fn(&str) -> bool,
) -> Result<String, String> {
    let listed = listed();
    let mut faults = Vec::new();
    let mut counts = [0; STATUSES.len()];
    let mut seen = BTreeSet::new();
    // The clauses so far that have no hole, which stand before their parts.
    let mut whole = BTreeSet::new();
    let mut last: Option<(Vec<u32>, &str)> = None;
    for line in table.lines() {
        let row = match Row::parse(line) {
            Ok(row) => row,
            Err(field) => {
                faults.push(format!("malformed row, {field}: {line:?}"));
                continue;
            }
        };
        let clause = row.clause;
        counts[row.status] += 1;
        if !seen.insert(clause) {
            faults.push(format!("duplicate clause {clause}"));
        } else if let Some((_, before)) = last.as_ref().filter(|(key, _)| *key > row.key) {
            faults.push(format!("clause {clause} is out of order after {before}"));
        }
        let second_level = clause.splitn(3, '.').take(2).collect::<Vec<_>>().join(".");
        if !listed.contains(&second_level) {
            faults.push(format!("{clause} is no clause of the standard"));
        }
        let status = STATUSES[row.status];
        let hole = matches!(status, "partial" | "gap");
        let mut fault = |text: &str| faults.push(format!("{status} clause {clause} {text}"));
        match (hole, row.issues.is_empty()) {
            (true, true) => fault("names no issue"),
            (false, false) => fault("names an issue"),
            _ => {}
        }
        match (status, row.evidence.is_empty()) {
            ("covered" | "partial", true) => fault("names no evidence"),
            ("out-of-scope", false) => fault("names evidence"),
            _ => {}
        }
        match (status, row.holes) {
            ("partial" | "gap", "-") => fault("describes no hole"),
            ("covered", holes) if holes != "-" => fault("describes a hole"),
            _ => {}
        }
        for item in row.evidence {
            let below = item.split('/').all(|p| !matches!(p, "" | "." | ".."));
            if !requirements.contains(item) && !(below && is_fixture(item)) {
                fault(&format!("names {item}, which is no requirement or fixture"));
            }
        }
        if hole {
            for (dot, _) in clause.match_indices('.') {
                if whole.contains(&clause[..dot]) {
                    let above = &clause[..dot];
                    faults.push(format!("clause {above} has a hole in {clause}"));
                }
            }
        } else {
            whole.insert(clause);
        }
        last = Some((row.key, clause));
    }
    for clause in listed.iter().filter(|c| !seen.contains(c.as_str())) {
        faults.push(format!("clause {clause} has no row"));
    }
    if !faults.is_empty() {
        return Err(faults.join("\n"));
    }
    let [covered, partial, gap, out] = counts;
    Ok(format!(
        "Clause coverage: {covered} covered, {partial} partial, {gap} gap, {out} out of scope"
    ))
}

/// The clause numbers of the standard down to the second level.
fn listed() -> Vec<String> {
    let clauses = SUBCLAUSES.iter().zip(1..).flat_map(|(&count, clause)| {
        let own = (count == 0).then(|| clause.to_string());
        own.into_iter()
            .chain((1..=count).map(move |n| format!("{clause}.{n}")))
    });
    clauses.chain(ANNEXES.map(String::from)).collect()
}

struct Row<'a> {
    clause: &'a str,
    /// Orders rows by the numbers of their clauses, annexes last.
    key: Vec<u32>,
    /// Index into [`STATUSES`].
    status: usize,
    issues: Vec<&'a str>,
    evidence: Vec<&'a str>,
    /// The holes, or why the clause is out of scope.
    holes: &'a str,
}

impl<'a> Row<'a> {
    /// The row of a line, or the field that is malformed.
    fn parse(line: &'a str) -> Result<Row<'a>, String> {
        let fields: Vec<&str> = line.split('\t').collect();
        let [clause, status, issues, evidence, holes] = fields[..] else {
            return Err(format!("{} fields instead of 5", fields.len()));
        };
        let bad = |name: &str, field: &str| format!("{name} {field:?}");
        let is_issue = |i: &&str| i.strip_prefix('#').and_then(decimal).is_some();
        if holes.trim().is_empty() {
            return Err(bad("holes", holes));
        }
        Ok(Row {
            clause,
            key: key(clause).ok_or_else(|| bad("clause number", clause))?,
            status: STATUSES
                .iter()
                .position(|s| *s == status)
                .ok_or_else(|| bad("status", status))?,
            issues: list(issues)
                .filter(|items| items.iter().all(is_issue))
                .ok_or_else(|| bad("issues", issues))?,
            evidence: list(evidence).ok_or_else(|| bad("evidence", evidence))?,
            holes,
        })
    }
}

/// The items of a list field, or nothing if one is empty.
fn list(field: &str) -> Option<Vec<&str>> {
    if field == "-" {
        return Some(Vec::new());
    }
    let items: Vec<&str> = field.split(' ').collect();
    items.iter().all(|i| !i.is_empty()).then_some(items)
}

/// The numbers of a clause. The first part can be the letter of an annex,
/// which comes after every clause.
fn key(clause: &str) -> Option<Vec<u32>> {
    let (first, rest) = clause.split_once('.').unwrap_or((clause, ""));
    let annex = || ANNEXES.iter().position(|a| first == a.to_string());
    let first = decimal(first).or_else(|| Some(1000 + annex()? as u32))?;
    let rest = rest.split('.').filter(|_| clause.contains('.'));
    std::iter::once(Some(first))
        .chain(rest.map(decimal))
        .collect()
}

/// A positive decimal without sign or leading zero.
fn decimal(text: &str) -> Option<u32> {
    let value: u32 = text.parse().ok()?;
    (value > 0 && value.to_string() == text).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::{check, listed};

    /// The outcome for a table of every listed clause, out of scope, in which
    /// `rows` stand in place of the row of `clause`.
    fn with(clause: &str, rows: &str) -> Result<String, String> {
        let mut table = String::new();
        for number in listed() {
            if number == clause {
                table += rows;
            } else {
                table += &format!("{number}\tout-of-scope\t-\t-\t-\n");
            }
        }
        let requirements = ["DT-04".to_string()].into();
        check(&table, &requirements, &|path| {
            path.ends_with("lit/a.vhd") || path == "lit//a.vhd"
        })
    }

    #[track_caller]
    fn fails(clause: &str, rows: &str, message: &str) {
        let error = with(clause, rows).unwrap_err();
        assert!(error.contains(message), "{error}");
    }

    #[test]
    fn a_table_of_every_clause_is_counted_by_status() {
        let rows = "10.9\tpartial\t#1 #20\tDT-04 lit/a.vhd\tsee below\n\
                    10.9.1\tcovered\t-\tlit/a.vhd\t-\n\
                    10.9.2\tgap\t#1\t-\tsee below\n";
        assert_eq!(
            with("10.9", rows).unwrap(),
            "Clause coverage: 1 covered, 1 partial, 1 gap, 203 out of scope"
        );
    }

    #[test]
    fn malformed_rows_name_the_bad_field() {
        for (row, field) in [
            ("10.9\tgap\t#1\t-", "4 fields instead of 5"),
            ("10.09\tgap\t#1\t-\tx", "clause number \"10.09\""),
            ("10.9.A\tgap\t#1\t-\tx", "clause number \"10.9.A\""),
            ("10.9\tunknown\t#1\t-\tx", "status \"unknown\""),
            ("10.9\tgap\t12\t-\tx", "issues \"12\""),
            ("10.9\tgap\t#1  #2\t-\tx", "issues \"#1  #2\""),
            ("10.9\tgap\t#1\t\tx", "evidence \"\""),
            ("10.9\tgap\t#1\t-\t", "holes \"\""),
        ] {
            fails(
                "10.9",
                &format!("{row}\n"),
                &format!("malformed row, {field}: "),
            );
        }
    }

    #[test]
    fn fields_fit_the_status() {
        for (row, message) in [
            (
                "covered\t#1\tDT-04\t-",
                "covered clause 10.9 names an issue",
            ),
            (
                "covered\t-\tDT-04\tx",
                "covered clause 10.9 describes a hole",
            ),
            (
                "partial\t#1\tDT-04\t-",
                "partial clause 10.9 describes no hole",
            ),
            ("gap\t#1\t-\t-", "gap clause 10.9 describes no hole"),
            (
                "out-of-scope\t#1\t-\t-",
                "out-of-scope clause 10.9 names an issue",
            ),
            (
                "out-of-scope\t-\tDT-04\t-",
                "out-of-scope clause 10.9 names evidence",
            ),
        ] {
            fails("10.9", &format!("10.9\t{row}\n"), message);
        }
    }

    #[test]
    fn a_hole_shows_in_the_rows_above_it() {
        for above in ["covered\t-\tDT-04", "out-of-scope\t-\t-"] {
            let rows = format!("10.9\t{above}\t-\n10.9.1.2\tgap\t#1\t-\tx\n");
            fails("10.9", &rows, "clause 10.9 has a hole in 10.9.1.2");
        }
    }

    #[test]
    fn evidence_lies_below_the_fixtures() {
        for path in ["../lit/a.vhd", "/lit/a.vhd", "./lit/a.vhd", "lit//a.vhd"] {
            let row = format!("10.9\tcovered\t-\t{path}\t-\n");
            fails("10.9", &row, &format!("10.9 names {path}, which"));
        }
    }

    #[test]
    fn rows_are_unique_and_in_order() {
        let row = "10.9\tout-of-scope\t-\t-\t-\n";
        fails("10.9", &row.repeat(2), "duplicate clause 10.9");
        let moved = format!("{row}10.8.1\tout-of-scope\t-\t-\t-\n");
        fails("10.9", &moved, "clause 10.8.1 is out of order after 10.9");
    }

    #[test]
    fn holes_name_an_issue() {
        fails("10.9", "10.9\tgap\t-\t-\t-\n", "10.9 names no issue");
        let partial = "10.9\tpartial\t-\tDT-04\t-\n";
        fails("10.9", partial, "10.9 names no issue");
    }

    #[test]
    fn evidence_is_given_and_exists() {
        let none = "10.9\tcovered\t-\t-\t-\n";
        fails("10.9", none, "10.9 names no evidence");
        let none = "10.9\tpartial\t#1\t-\t-\n";
        fails("10.9", none, "10.9 names no evidence");
        for missing in ["DT-99", "lit/b.vhd"] {
            let row = format!("10.9\tcovered\t-\tDT-04 {missing}\t-\n");
            let message = format!("10.9 names {missing}, which is no requirement or fixture");
            fails("10.9", &row, &message);
        }
    }

    #[test]
    fn the_clauses_are_those_of_the_standard() {
        assert_eq!(listed().len(), 204);
        fails("10.9", "", "clause 10.9 has no row");
        for unknown in ["10.15", "10.15.1", "A.1"] {
            let clause = if unknown == "A.1" { "A" } else { "10.14" };
            let row = |c: &str| format!("{c}\tout-of-scope\t-\t-\t-\n");
            let message = format!("{unknown} is no clause of the standard");
            fails(clause, &(row(clause) + &row(unknown)), &message);
        }
    }
}
