//! The overload resolution table: every case of `tests/overloads/*.vhd`
//! is analysed on its own, and each row states the type and the
//! interpretation downto must give one expression.
//!
//! A case starts at a `-- CASE: <id> <words>` line. Its header lines, up to
//! the first line that is not a `--` comment, are:
//!
//! - `-- TOOLS: accept`, `-- TOOLS: reject`, or `-- TOOLS: nvc=<verdict>
//!   ghdl=<verdict>` when the reference tools disagree: what NVC 1.23.1 and
//!   GHDL 6.1.0 do with the case;
//! - `-- RUN: <top> <output>`: what both tools print when they run `<top>`,
//!   or `-- RUN: <top> nvc=<output> ghdl=<output>`;
//! - `-- ROW: <expression> => <fact>`: the expression with this source
//!   text has this fact, as `downto exprs` prints it. When several
//!   expressions have that text, `<expression> @<n>` names the n-th in
//!   source order;
//! - `-- UNDECIDED: <expression> => <fact>`: the tools disagree; the
//!   expression is deferred, or has the fact 0016 documents;
//! - `-- DEFERRED: <expression>`: the expression is deferred;
//! - `-- ERROR: <code> <expression>`: a diagnostic with this code at the
//!   expression;
//! - `-- LIMITATION: <words>`: both tools reject the case, but it is in the
//!   disputed family of decision 0016, so typing defers it instead of
//!   diagnosing it. The case has DEFERRED rows, each deferred as
//!   `disputed`, and no diagnostic;
//! - `-- LRM: <clauses>`: the tools disagree on the case, and the clauses
//!   of IEEE 1076-2008 named require an error, so typing diagnoses it. The
//!   case has its ERROR rows and no ROW row.
//!
//! A case whose tools accept it has no diagnostic. A case they reject has
//! one at least, unless it is a recorded limitation, and the diagnostics
//! are exactly its `ERROR` rows. A case
//! they disagree on, in accepting it or in the value they print, has no
//! diagnostic and no `ROW` row.
use downto::SourceId;
use downto::api::Session;
use std::path::Path;

#[derive(Debug, Default)]
pub struct Case {
    pub file: String,
    pub id: String,
    pub tools: String,
    /// The tools print different values.
    pub disputed: bool,
    /// Rejected by both tools, deferred by typing: a known limitation.
    pub limitation: bool,
    /// The LRM clauses that require the error on a case the tools disagree
    /// on, or empty.
    pub lrm: String,
    pub rows: Vec<Row>,
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum Row {
    Is(String, String),
    Undecided(String, String),
    Deferred(String),
    Error(String, String),
}

pub fn cases() -> Vec<Case> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/overloads");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "vhd"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&path).unwrap();
        let mut case: Option<Case> = None;
        let mut header = false;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("-- CASE: ") {
                out.extend(case.take());
                let id = rest.split_whitespace().next().unwrap_or_default();
                case = Some(Case {
                    file: name.clone(),
                    id: id.to_owned(),
                    ..Case::default()
                });
                header = true;
                continue;
            }
            let Some(c) = case.as_mut() else { continue };
            if header && line.starts_with("--") {
                let body = line.trim_start_matches('-').trim();
                let (key, value) = body.split_once(": ").unwrap_or((body, ""));
                let pair = |v: &str| {
                    let (x, f) = v
                        .rsplit_once(" => ")
                        .unwrap_or_else(|| panic!("{name} {}: no `=>` in {v}", c.id));
                    (x.trim().to_owned(), f.trim().to_owned())
                };
                match key {
                    "TOOLS" => c.tools = value.trim().to_owned(),
                    "RUN" => c.disputed = value.contains(" nvc="),
                    "LIMITATION" => c.limitation = true,
                    "LRM" => c.lrm = value.trim().to_owned(),
                    "ROW" => {
                        let (x, f) = pair(value);
                        c.rows.push(Row::Is(x, f));
                    }
                    "UNDECIDED" => {
                        let (x, f) = pair(value);
                        c.rows.push(Row::Undecided(x, f));
                    }
                    "DEFERRED" => c.rows.push(Row::Deferred(value.trim().to_owned())),
                    "ERROR" => {
                        let (code, x) = value.trim().split_once(' ').unwrap_or((value, ""));
                        c.rows
                            .push(Row::Error(code.to_owned(), x.trim().to_owned()));
                    }
                    _ => {}
                }
                continue;
            }
            header = false;
            c.text.push_str(line);
            c.text.push('\n');
        }
        out.extend(case);
    }
    out
}

/// The dump lines of a case: (start, end, source text, fact).
pub type Line = (usize, usize, String, String);

/// The diagnostics of a case: (start, end, code, message).
pub type Diag = (usize, usize, String, String);

pub fn analyse(text: &str) -> (Vec<Line>, Vec<Diag>) {
    let mut s = Session::default();
    s.set_file(SourceId(0), "t.vhd", "work", text);
    let report = s.exprs(false, &[]);
    let mut lines = Vec::new();
    for unit in &report.units {
        for l in &unit.lines {
            let (range, rest) = l.split_once(' ').unwrap_or_default();
            let (a, b) = range.split_once("..").unwrap_or_default();
            let (x, f) = rest.rsplit_once(" : ").unwrap_or_default();
            lines.push((
                a.parse().unwrap_or(0),
                b.parse().unwrap_or(0),
                x.to_owned(),
                f.to_owned(),
            ));
        }
    }
    lines.sort();
    lines.dedup();
    let diags = report
        .types
        .diagnostics
        .iter()
        .map(|(_, d)| {
            (
                d.span.range.start,
                d.span.range.end,
                d.code.to_owned(),
                d.message.clone(),
            )
        })
        .collect();
    (lines, diags)
}

fn check(case: &Case) -> Vec<String> {
    let mut problems = Vec::new();
    let (lines, diags) = analyse(&case.text);
    let find = |x: &str| -> Vec<&Line> {
        let (text, nth) = match x.rsplit_once(" @") {
            Some((t, n)) if n.parse::<usize>().is_ok() => (t, n.parse::<usize>().ok()),
            _ => (x, None),
        };
        let mut all: Vec<&Line> = lines.iter().filter(|l| l.2 == text).collect();
        all.dedup_by_key(|l| (l.0, l.1));
        match nth {
            Some(n) => all.into_iter().skip(n.saturating_sub(1)).take(1).collect(),
            None if all.len() > 1 => Vec::new(),
            None => all,
        }
    };
    let mut expected_errors = Vec::new();
    for row in &case.rows {
        let x = match row {
            Row::Is(x, _) | Row::Undecided(x, _) | Row::Deferred(x) | Row::Error(_, x) => x,
        };
        let found = find(x);
        if found.is_empty() {
            problems.push(format!("no expression `{x}`, or several: name one with @n"));
            continue;
        }
        for l in found {
            let ok = match row {
                Row::Is(_, f) => l.3 == *f,
                Row::Undecided(_, f) => l.3 == *f || l.3.starts_with("deferred"),
                // A limitation is deferred as disputed, for no other reason.
                Row::Deferred(_) if case.limitation => l.3 == "deferred (disputed)",
                Row::Deferred(_) => l.3.starts_with("deferred"),
                Row::Error(code, _) => {
                    expected_errors.push((l.0, l.1, code.clone()));
                    diags
                        .iter()
                        .any(|d| d.0 == l.0 && d.1 == l.1 && d.2 == *code)
                }
            };
            if !ok {
                let want = match row {
                    Row::Is(_, f) => f.clone(),
                    Row::Undecided(_, f) => format!("deferred or {f}"),
                    Row::Deferred(_) if case.limitation => "deferred (disputed)".into(),
                    Row::Deferred(_) => "deferred".into(),
                    Row::Error(code, _) => format!("error {code}"),
                };
                problems.push(format!("`{x}`: {} where {want} is expected", l.3));
            }
        }
    }
    for d in &diags {
        if !expected_errors.contains(&(d.0, d.1, d.2.clone())) {
            problems.push(format!("unexpected {} at {}..{}: {}", d.2, d.0, d.1, d.3));
        }
    }
    let errors = case
        .rows
        .iter()
        .filter(|r| matches!(r, Row::Error(..)))
        .count();
    let decided = case
        .rows
        .iter()
        .filter(|r| matches!(r, Row::Is(..)))
        .count();
    let disputed = case.disputed || case.tools.starts_with("nvc=");
    let clause = |s: &str| {
        let s = s.trim();
        !s.is_empty()
            && s.split('.')
                .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    if !case.lrm.is_empty() && !case.lrm.split(',').all(clause) {
        problems.push(format!(
            "`LRM: {}` is not a list of clause numbers",
            case.lrm
        ));
    }
    if !case.lrm.is_empty() && (!case.tools.starts_with("nvc=") || errors == 0 || decided > 0) {
        problems.push(
            "an LRM case is one the tools disagree on, with ERROR rows and no ROW row".into(),
        );
    }
    if disputed && (decided > 0 || (errors > 0 && case.lrm.is_empty())) {
        problems.push("the tools disagree: only UNDECIDED and DEFERRED rows".into());
    }
    let deferred = case
        .rows
        .iter()
        .filter(|r| matches!(r, Row::Deferred(_)))
        .count();
    if case.limitation && (case.tools != "reject" || errors > 0 || deferred == 0) {
        problems.push(
            "a LIMITATION is rejected by both tools, with DEFERRED rows and no ERROR row".into(),
        );
    }
    match case.tools.as_str() {
        "accept" if errors > 0 => problems.push("accepted by both tools, but an ERROR row".into()),
        "reject" if errors == 0 && !case.limitation => {
            problems.push("rejected by both tools, but no ERROR row".into())
        }
        "accept" | "reject" => {}
        t if t.starts_with("nvc=") && t.contains(" ghdl=") => {}
        t => problems.push(format!("bad TOOLS line `{t}`")),
    }
    if !problems.is_empty() {
        let mut dump = String::new();
        for l in &lines {
            dump.push_str(&format!("    {}..{} {} : {}\n", l.0, l.1, l.2, l.3));
        }
        problems.push(format!("the expressions:\n{dump}"));
    }
    problems
}

/// Every row of the overload table holds. Prints the number of cases and
/// rows of each kind.
#[test]
fn overload_table() {
    let cases = cases();
    let mut failures = Vec::new();
    let (mut is, mut undecided, mut deferred, mut errors) = (0, 0, 0, 0);
    let mut ids = std::collections::BTreeSet::new();
    for case in &cases {
        assert!(ids.insert(case.id.clone()), "duplicate case {}", case.id);
        assert!(!case.rows.is_empty(), "{}: no rows", case.id);
        for r in &case.rows {
            match r {
                Row::Is(..) => is += 1,
                Row::Undecided(..) => undecided += 1,
                Row::Deferred(..) => deferred += 1,
                Row::Error(..) => errors += 1,
            }
        }
        let p = check(case);
        if !p.is_empty() {
            failures.push(format!("{} {}:\n  {}", case.file, case.id, p.join("\n  ")));
        }
    }
    let limitations = cases.iter().filter(|c| c.limitation).count();
    let lrm: Vec<String> = cases
        .iter()
        .filter(|c| !c.lrm.is_empty())
        .map(|c| format!("{} ({})", c.id, c.lrm))
        .collect();
    println!(
        "{} cases, {} rows: {is} decided, {undecided} undecided, {deferred} deferred, {errors} errors; {limitations} limitations; diagnosed by the LRM where the tools disagree: {}",
        cases.len(),
        is + undecided + deferred + errors,
        lrm.join(", ")
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
