//! The language server's navigation against the batch actions: every name
//! use that `bind` resolves gets the declaration binding or typing gives
//! it, definition answers each occurrence with its targets, and references
//! are the exact inverse of definition, over every corpus design and every
//! lit fixture. The scripted sessions are the fixtures of
//! `tests/lit/serve/navigation`.
mod common;

use common::lsp;
use common::pool;
use downto::api::{Category, Target};
use downto::resolve::{Def, Res};
use downto::serve::lines::LineIndex;
use downto::serve::{self, Config, ProjectFile, Server};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

type Input = (String, Vec<(String, String, String)>);

/// Every corpus design, and every lit fixture of every stage, its parts as
/// files or the fixture as one file.
fn inputs() -> Vec<Input> {
    let mut inputs: Vec<Input> = common::corpus::designs()
        .into_iter()
        .map(|d| {
            let files = d
                .files
                .iter()
                .map(|f| (f.path.clone(), f.library.clone(), f.text.clone()))
                .collect();
            (format!("corpus/{}", d.name), files)
        })
        .collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/lit");
    let mut paths = Vec::new();
    common::edits::lit_fixtures(&root, &mut paths);
    paths.sort();
    for path in &paths {
        let text = std::fs::read_to_string(path).unwrap();
        let mut parts = lsp::fixture_parts(&text);
        // The script of a serve fixture is not VHDL.
        parts.retain(|(name, _, _)| name != "session");
        if parts.is_empty() {
            parts.push(("input.vhd".to_owned(), "work".to_owned(), text));
        }
        inputs.push((path.strip_prefix(&root).unwrap().display().to_string(), parts));
    }
    inputs
}

/// A server over the files of an input, each open as a buffer, answering
/// requests one at a time.
struct Nav {
    server: Server,
    uris: Vec<String>,
    lines: Vec<LineIndex>,
    next: i64,
}

impl Nav {
    fn new(files: &[(String, String, String)]) -> Self {
        let config = Config {
            files: files
                .iter()
                .map(|(path, library, text)| ProjectFile {
                    library: library.clone(),
                    path: format!("/work/{path}"),
                    text: text.clone(),
                })
                .collect(),
            ..Config::default()
        };
        let mut server = Server::new(config);
        let uris: Vec<String> = files
            .iter()
            .map(|(path, _, _)| serve::file_uri(&format!("/work/{path}")))
            .collect();
        let mut out = Vec::new();
        let mut handle = |msg: Value| {
            server.handle(Ok(msg), &mut out).unwrap();
        };
        handle(json!({"jsonrpc":"2.0","id":0,"method":"initialize","params":{}}));
        handle(json!({"jsonrpc":"2.0","method":"initialized","params":{}}));
        for ((_, _, text), uri) in files.iter().zip(&uris) {
            handle(json!({"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"vhdl","version":1,"text":text}}}));
        }
        server.publish(&mut out).unwrap();
        Self {
            server,
            uris,
            lines: files.iter().map(|(_, _, t)| LineIndex::new(t)).collect(),
            next: 1,
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let mut out = Vec::new();
        self.server
            .handle(
                Ok(json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})),
                &mut out,
            )
            .unwrap();
        let reply = lsp::frames(&out)
            .into_iter()
            .find(|m| m["id"] == id)
            .expect("a reply");
        assert!(reply.get("error").is_none(), "{method} {params}: {reply}");
        reply["result"].clone()
    }

    fn position(&self, file: usize, byte: usize) -> Value {
        let (line, character) = self.lines[file].position(byte);
        json!({"line":line,"character":character})
    }

    fn location(&self, file: usize, range: &std::ops::Range<usize>) -> Value {
        json!({"uri":self.uris[file],"range":{"start":self.position(file, range.start),"end":self.position(file, range.end)}})
    }

    fn at(&self, file: usize, byte: usize) -> Value {
        json!({"textDocument":{"uri":self.uris[file]},"position":self.position(file, byte)})
    }
}

/// What an input's check found, for the totals.
#[derive(Default)]
struct Counts {
    uses: usize,
    occurrences: usize,
    typed: usize,
    targets: usize,
}

/// The checks of one input; the first disagreement fails it.
fn check(name: &str, files: &[(String, String, String)]) -> Counts {
    let mut nav = Nav::new(files);
    let mut counts = Counts::default();
    let session = nav.server.session();
    // A file named twice is one document, opened once, under the first id.
    let mut first: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, (path, _, _)) in files.iter().enumerate() {
        first.entry(path.as_str()).or_insert(i);
    }
    let file_of = |id: downto::SourceId| id.0 as usize;
    let marks: Vec<_> = (0..files.len())
        .map(|i| session.marks(downto::SourceId(i as u32)).unwrap())
        .collect();
    // 1. Every use of the bind action has the occurrence its resolution
    //    gives, or none where it denotes nothing navigable.
    let report = session.resolve(false);
    // A body completing a declaration names that declaration: a use that
    // resolution takes to the body navigates where the body's name does.
    let declared = |t: Target| -> Target {
        let Some(span) = session.target_span(&t) else {
            return t;
        };
        let Some(file) = marks.get(file_of(span.source)) else {
            return t;
        };
        let body = file
            .occurrences
            .iter()
            .find(|o| o.range == span.range && !o.declaration && o.targets.len() == 1);
        match body {
            Some(o) => o.targets[0].clone(),
            None => t,
        }
    };
    for unit in &report.units {
        let f = file_of(unit.file);
        for u in &unit.uses {
            counts.uses += 1;
            let found: Vec<_> = marks[f]
                .occurrences
                .iter()
                .filter(|o| o.range == u.range && !o.declaration)
                .collect();
            let what = format!(
                "{name}: {} {}..{} {} -> {}",
                files[f].0, u.range.start, u.range.end, u.name, u.text
            );
            match &u.res {
                Res::Def(d) | Res::Formal(Some(d)) => {
                    let want = Target::Def(d.clone()).plain();
                    assert_eq!(session.target_span(&want), u.target, "{what}");
                    let want = declared(want);
                    assert_eq!(found.len(), 1, "{what}: {found:?}");
                    assert_eq!(found[0].targets, vec![want.clone()], "{what}");
                    assert!(
                        matches!(u.category, Category::Declaration | Category::Label | Category::Formal),
                        "{what}"
                    );
                }
                Res::Overloaded(ds) => {
                    assert_eq!(found.len(), 1, "{what}: {found:?}");
                    let candidates: Vec<Target> =
                        ds.iter().map(|d| declared(Target::Def(d.clone()).plain())).collect();
                    if found[0].targets.len() == 1 {
                        counts.typed += 1;
                    }
                    for t in &found[0].targets {
                        let ok = match t {
                            Target::Def(_) => candidates.contains(t),
                            // A predefined operation is a candidate as the
                            // implicit operations of its type.
                            Target::Implicit(downto::ty::Ty::Decl(k), _) => {
                                candidates.contains(&Target::Def(Def::Implicit(k.clone())))
                            }
                            Target::Implicit(..) => false,
                        };
                        assert!(
                            ok,
                            "{what}: {} is not among {:?}",
                            session.describe_target(t, u.name.as_str()),
                            u.candidates
                        );
                    }
                }
                Res::Deferred(_) | Res::Formal(None) => {
                    assert!(found.len() <= 1, "{what}: {found:?}");
                    for o in &found {
                        counts.typed += 1;
                        for t in &o.targets {
                            let Target::Def(Def::Decl(k)) = t else {
                                panic!("{what}: {t:?}");
                            };
                            assert_eq!(k.name, u.name, "{what}");
                        }
                    }
                }
                Res::PredefinedAttribute | Res::Unresolved => {
                    assert!(found.is_empty(), "{what}: {found:?}");
                }
            }
        }
    }
    // 2. Definition answers each occurrence with the defining names of its
    //    targets in the session's files.
    let mut inverse: BTreeMap<String, (usize, usize, BTreeSet<String>)> = BTreeMap::new();
    let mut expected: Vec<(usize, std::ops::Range<usize>, Value)> = Vec::new();
    for (f, m) in marks.iter().enumerate() {
        if first[files[f].0.as_str()] != f {
            continue;
        }
        for (i, o) in m.occurrences.iter().enumerate() {
            counts.occurrences += 1;
            // No two occurrences share a range: the position names one.
            if let Some(next) = m.occurrences.get(i + 1) {
                assert_ne!(o.range, next.range, "{name}: {} {o:?} {next:?}", files[f].0);
            }
            let mut want: Vec<Value> = Vec::new();
            for t in &o.targets {
                let Some(span) = session.target_span(t) else {
                    continue;
                };
                let tf = file_of(span.source);
                if tf >= files.len() {
                    continue;
                }
                let tf = first[files[tf].0.as_str()];
                let loc = nav.location(tf, &span.range);
                if !want.contains(&loc) {
                    want.push(loc.clone());
                }
                if !o.declaration {
                    inverse
                        .entry(loc.to_string())
                        .or_insert_with(|| (tf, span.range.start, BTreeSet::new()))
                        .2
                        .insert(nav.location(f, &o.range).to_string());
                }
            }
            let want = match want.len() {
                0 => Value::Null,
                1 => want.pop().unwrap(),
                _ => Value::Array(want),
            };
            expected.push((f, o.range.clone(), want));
        }
    }
    for (f, range, want) in expected {
        let got = nav.request("textDocument/definition", nav.at(f, range.start));
        assert_eq!(got, want, "{name}: definition at {} {range:?}", files[f].0);
    }
    // 3. References at a defining name are the occurrences whose definition
    //    includes it, and with includeDeclaration the defining name too;
    //    document highlights are those of its document with it.
    for (loc, (tf, start, uses)) in &inverse {
        counts.targets += 1;
        let at = nav.at(*tf, *start);
        let mut params = at.clone();
        params["context"] = json!({"includeDeclaration":false});
        let got: BTreeSet<String> = nav
            .request("textDocument/references", params.clone())
            .as_array()
            .unwrap()
            .iter()
            .map(Value::to_string)
            .collect();
        assert_eq!(&got, uses, "{name}: references of {loc}");
        params["context"] = json!({"includeDeclaration":true});
        let got: BTreeSet<String> = nav
            .request("textDocument/references", params)
            .as_array()
            .unwrap()
            .iter()
            .map(Value::to_string)
            .collect();
        let mut with = uses.clone();
        with.insert(loc.clone());
        assert_eq!(got, with, "{name}: references of {loc} with its declaration");
        let uri = &nav.uris[*tf];
        let want: BTreeSet<String> = with
            .iter()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .filter(|l| l["uri"] == *uri)
            .map(|l| json!({"range":l["range"],"kind":1}).to_string())
            .collect();
        let got: BTreeSet<String> = nav
            .request("textDocument/documentHighlight", at.clone())
            .as_array()
            .unwrap()
            .iter()
            .map(Value::to_string)
            .collect();
        assert_eq!(got, want, "{name}: highlights of {loc}");
        // Hover describes the declaration.
        let hover = nav.request("textDocument/hover", at);
        assert!(hover["contents"]["value"].as_str().is_some_and(|s| !s.is_empty()), "{name}: hover of {loc}: {hover}");
    }
    counts
}

/// Definition agrees with batch binding and typing, and references are its
/// exact inverse, over every corpus design and every lit fixture.
#[test]
fn definition_agrees_with_bind_and_references_invert_it() {
    let inputs = inputs();
    let counts = pool::map(&inputs, |(name, _)| name.clone(), || (), |_, (name, files)| {
        check(name, files)
    });
    let uses: usize = counts.iter().map(|c| c.uses).sum();
    let typed: usize = counts.iter().map(|c| c.typed).sum();
    let targets: usize = counts.iter().map(|c| c.targets).sum();
    // The inputs exercise what typing decides as well as what binding does.
    assert!(uses > 80_000 && typed > 8_000 && targets > 18_000, "{uses} {typed} {targets}");
}
