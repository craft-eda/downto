//! Native tests of the design stage: every top of the corpus gives a design
//! with the diagnostics of elaboration, the JSON is canonical, the dumps do
//! not depend on the order of the files, and a unit is shared across edits
//! that only move text.
use downto::SourceId;
use downto::api::{ArchDefault, DesignReport, ElabRequest, Session};
use downto::design::{DesignUnit, GenericKind, Known, Part, Reason, TypeKind, Value, code};
use downto::dump;
use std::fmt::Write as _;
use std::sync::Arc;

mod common;
use common::corpus::{designs, files_of};
use common::pool;
use common::session::Reused;

fn session(files: &[(&str, &str, &str)]) -> Session {
    let mut s = Session::default();
    for (i, (path, library, text)) in files.iter().enumerate() {
        s.set_file(SourceId(i as u32), path, library, *text);
    }
    s
}

fn request(top: &downto_testdata::Top, arch_default: ArchDefault) -> ElabRequest {
    let mut req = ElabRequest::new(&top.library, &top.unit);
    req.generics = top.generics.clone();
    req.arch_default = arch_default;
    req
}

/// JSON with the members of objects in their order and numbers as written,
/// which is all the canonical form fixes.
enum Json {
    Null,
    Number(String),
    String(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn space(&mut self) {
        let rest = &self.text[self.at..];
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\r', '\n']).len();
    }

    fn eat(&mut self, c: char) -> bool {
        self.space();
        let found = self.text[self.at..].starts_with(c);
        if found {
            self.at += c.len_utf8();
        }
        found
    }

    fn string(&mut self) -> String {
        assert!(self.eat('"'), "a string at {}", self.at);
        let start = self.at;
        let mut escaped = false;
        for (i, c) in self.text[start..].char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => {
                    self.at = start + i + 1;
                    return serde_json::from_str(&self.text[start - 1..self.at]).unwrap();
                }
                _ => {}
            }
        }
        panic!("an unterminated string at {start}")
    }

    fn value(&mut self) -> Json {
        self.space();
        let rest = &self.text[self.at..];
        if self.eat('{') {
            let mut members = Vec::new();
            while !self.eat('}') {
                assert!(members.is_empty() || self.eat(','), "a comma at {}", self.at);
                let name = self.string();
                assert!(self.eat(':'), "a colon at {}", self.at);
                members.push((name, self.value()));
            }
            Json::Object(members)
        } else if self.eat('[') {
            let mut items = Vec::new();
            while !self.eat(']') {
                assert!(items.is_empty() || self.eat(','), "a comma at {}", self.at);
                items.push(self.value());
            }
            Json::List(items)
        } else if rest.starts_with('"') {
            Json::String(self.string())
        } else if rest.starts_with("null") {
            self.at += 4;
            Json::Null
        } else {
            let len = rest
                .find(|c: char| !c.is_ascii_digit() && c != '-')
                .unwrap_or(rest.len());
            let number = &rest[..len];
            let value: i64 = number.parse().unwrap_or_else(|_| panic!("a value at {}", self.at));
            self.at += len;
            Json::Number(value.to_string())
        }
    }
}

fn write(json: &Json, out: &mut String) {
    match json {
        Json::Null => out.push_str("null"),
        Json::Number(n) => out.push_str(n),
        Json::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Json::List(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out);
            }
            out.push(']');
        }
        Json::Object(members) => {
            out.push('{');
            for (i, (name, item)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                let _ = write!(out, "{}:", serde_json::to_string(name).unwrap());
                write(item, out);
            }
            out.push('}');
        }
    }
}

/// Parse the JSON of a report and write it again without white space.
fn reserialised(text: &str) -> String {
    let mut p = Parser { text, at: 0 };
    let json = p.value();
    p.space();
    assert_eq!(p.at, text.len(), "one JSON value");
    let mut out = String::new();
    write(&json, &mut out);
    out.push('\n');
    out
}

/// The root as the dump of `elab` shows it: the names of the unit, then the
/// generic constants, each with its value where that is an integer, and the
/// ports with their modes.
fn header(dump: &str) -> Vec<String> {
    let mut lines = dump.lines();
    let first = lines.next().unwrap();
    let unit = first.split(' ').nth(1).unwrap();
    let mut out = vec![unit.to_owned()];
    for line in lines {
        // A name can be an extended identifier with spaces.
        let Some((declared, rest)) = line.split_once(" : ") else {
            continue;
        };
        if let Some(name) = declared.strip_prefix("  generic ") {
            let value = rest.split_once(" = ").and_then(|(_, v)| v.parse::<i64>().ok());
            out.push(format!("{name} {value:?}"));
        } else if let Some(name) = declared.strip_prefix("  port ") {
            let mode = rest.split(' ').next().unwrap();
            out.push(format!("{name} {mode}"));
        }
    }
    out
}

/// The same of a unit.
fn header_of(unit: &DesignUnit) -> Vec<String> {
    let u = &unit.unit;
    let mut out = vec![format!("{}.{}({})", u.library, u.entity, u.architecture)];
    for g in &u.generics {
        let value = match &g.kind {
            GenericKind::Constant {
                ty: Known::Known(t),
                value: Known::Known(Value::Integer(v)),
            } if matches!(u.types[t.index()].kind, TypeKind::Integer { .. }) => Some(*v),
            _ => None,
        };
        out.push(format!("{} {value:?}", g.name));
    }
    for p in &u.ports {
        let mode = format!("{:?}", p.mode).to_lowercase();
        out.push(format!("{} {mode}", u.objects[p.object.index()].name));
    }
    out
}

/// Every top of the corpus gives one unit, the root `elab` shows with its
/// generics and ports, with the diagnostics of `elab`
/// and no more than warnings of this stage beside them, the parts this
/// version leaves out listed, and JSON that is canonical.
#[test]
fn corpus_tops_have_designs() {
    let designs = designs();
    let results = pool::map(&designs, |d| d.name.clone(), Reused::new, |r, design| {
        let s = r.load(&files_of(&design.files));
        let mut problems = Vec::new();
        let mut counts = [0usize; 5];
        for (n, top) in design.tops.iter().enumerate() {
            let req = request(top, ArchDefault::LastInFileOrder);
            let name = format!("{} {}", design.name, n + 1);
            let elab = s.elab(&req).unwrap();
            let report = s.design(&req).unwrap();
            let (own, earlier): (Vec<_>, Vec<_>) = report
                .diagnostics
                .iter()
                .cloned()
                .partition(|(_, d)| d.code == code::UNKNOWN);
            if earlier != elab.diagnostics {
                problems.push(format!("{name}: the diagnostics are not those of elab"));
            }
            let json = dump::design_json(&report);
            if reserialised(&json) != json {
                problems.push(format!("{name}: the JSON is not canonical"));
            }
            let text = dump::design(&report);
            if !text.starts_with("downto-design 1\ntop: ")
                || text.matches("not yet emitted: ").count() != 7
            {
                problems.push(format!("{name}: {text}"));
            }
            let [unit] = report.design.units.as_slice() else {
                problems.push(format!("{name}: {} units", report.design.units.len()));
                continue;
            };
            let (seen, shown) = (header(&dump::elab(&elab)), header_of(unit));
            if seen != shown {
                problems.push(format!("{name}: elab {seen:?}, design {shown:?}"));
            }
            assert_eq!(unit.spans.len(), unit.unit.ports.len() + unit.unit.generics.len() + 2);
            for (u, e) in unit.unit.unknowns.iter().zip(&unit.explanations) {
                println!("{name}: {}: {}", u.reason.word(), e.message);
            }
            let explained = unit.explanations.len() == unit.unit.unknowns.len()
                && own.len() <= unit.explanations.len();
            if !explained {
                problems.push(format!("{name}: an unknown has no diagnostic"));
            }
            counts[0] += 1;
            counts[1] += unit.unit.generics.len();
            counts[2] += unit.unit.ports.len();
            counts[3] += unit.unit.types.len();
            counts[4] += unit.unit.unknowns.len();
        }
        (problems, counts)
    });
    let mut total = [0usize; 5];
    let mut failures = Vec::new();
    for (problems, counts) in results {
        failures.extend(problems);
        for (t, c) in total.iter_mut().zip(counts) {
            *t += c;
        }
    }
    let [tops, generics, ports, types, unknowns] = total;
    println!(
        "design: {tops} tops, {generics} generics, {ports} ports, {types} types, {unknowns} unknowns"
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(tops > 400 && ports > 0 && generics > 0);
}

/// The text, the JSON and the diagnostics of a design are the same in every
/// order the host adds the files in, and so under other ids.
#[test]
fn designs_do_not_depend_on_file_order() {
    let designs = designs();
    let render = |report: &DesignReport| {
        let mut out = dump::design(report) + &dump::design_json(report);
        for (path, d) in &report.diagnostics {
            let _ = writeln!(out, "{path}:{:?}: {}: {}", d.span.range, d.code, d.message);
        }
        out
    };
    let results = pool::map(&designs, |d| d.name.clone(), || (), |_, design| {
        // One top per design: every top of one reads the same files.
        let top = design.tops.first()?;
        let req = request(top, ArchDefault::Sole);
        let files = files_of(&design.files);
        let mut reversed = files.clone();
        reversed.reverse();
        let mut rotated = files.clone();
        rotated.rotate_left(files.len() / 2);
        let first = render(&session(&files).design(&req).unwrap());
        let same = [reversed, rotated]
            .iter()
            .all(|order| render(&session(order).design(&req).unwrap()) == first);
        (!same).then(|| design.name.clone())
    });
    let failures: Vec<String> = results.into_iter().flatten().collect();
    assert!(failures.is_empty(), "designs that depend on the order: {failures:?}");
}

const TOP: &str = "entity top is
  generic (n : natural := 4);
  port (d : in bit_vector(n - 1 downto 0); q : out bit_vector);
end entity;
architecture rtl of top is
begin
end architecture;
";

/// The typed data of a small design, as a consumer reads it.
#[test]
fn a_design_is_typed_data() {
    let s = session(&[("t.vhd", "work", TOP)]);
    let report = s.design(&ElabRequest::new("work", "top")).unwrap();
    let design = &report.design;
    let top = &design.units[design.top.unwrap().index()];
    let unit = &top.unit;
    assert_eq!(unit.entity.as_str(), "top");
    assert!(!unit.is_complete() && unit.pending.contains(&Part::Processes));
    let GenericKind::Constant { value, .. } = &unit.generics[0].kind else {
        panic!("a constant");
    };
    assert_eq!(value, &Known::Known(Value::Integer(4)));
    let span = top.span(unit.generics[0].span);
    assert_eq!(&TOP[span.start..span.end], "n");
    assert_eq!(design.files[span.file as usize].id, SourceId(0));
    assert_eq!(unit.unknowns[0].reason, Reason::Unconstrained);
    assert_eq!(top.explanations[0].code, code::UNKNOWN);
    let (_, warning) = &report.diagnostics[0];
    assert_eq!(warning.message, top.explanations[0].message);
}

/// An edit that only moves text gives the same unit, in the same
/// allocation, with new places; an edit of a value gives another.
#[test]
fn moving_text_keeps_the_unit() {
    let mut s = session(&[("t.vhd", "work", TOP)]);
    let req = ElabRequest::new("work", "top");
    let before = s.design(&req).unwrap().design;
    let moved = format!("-- A new first line.\n{TOP}");
    s.set_file(SourceId(0), "t.vhd", "work", moved.as_str());
    let after = s.design(&req).unwrap().design;
    assert!(Arc::ptr_eq(&before.units[0].unit, &after.units[0].unit));
    assert_ne!(before.units[0].spans, after.units[0].spans);
    let fresh = session(&[("t.vhd", "work", &moved)]).design(&req).unwrap();
    assert_eq!(after, fresh.design);
    let edited = TOP.replace(":= 4", ":= 5");
    s.set_file(SourceId(0), "t.vhd", "work", edited.as_str());
    let changed = s.design(&req).unwrap().design;
    assert_ne!(changed.units[0].unit, before.units[0].unit);
    let fresh = session(&[("t.vhd", "work", &edited)]).design(&req).unwrap();
    assert_eq!(changed, fresh.design);
}

/// A root that does not exist, no root and a format of another action are
/// usage errors: exit status 2 with no design, as for `downto elab`.
#[test]
fn design_usage_errors_print_no_design() {
    let s = session(&[("t.vhd", "work", TOP)]);
    let missing = ElabRequest::new("work", "missing");
    assert_eq!(
        s.design(&missing).unwrap_err(),
        s.elab(&missing).unwrap_err()
    );
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/lit/design/empty_entity.vhd"
    );
    for (args, message) in [
        (vec!["--top", "work.missing"], "no unit work.missing"),
        (vec![], "--top LIB.UNIT[(ARCH)] names the root"),
        (
            vec!["--top", "work.top", "--format=facts"],
            "--format takes text or json, not facts",
        ),
    ] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_downto"))
            .arg("design")
            .args(&args)
            .arg(file)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert_eq!(stderr, format!("downto: {message}\n"));
    }
}
