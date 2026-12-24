//! The language server: its diagnostics against batch eval after random
//! edits, its robustness against malformed input, the work an edit costs,
//! and the command line. The scripted sessions are the lit fixtures of
//! `tests/lit/serve`.
mod common;

use common::lsp::{self, Client, Options};
use common::mutate::Rng;
use common::pool;
use downto::api::Target;
use downto::serve::{self, Config, ProjectFile, Server};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Whether navigation is compared with a fresh server after every check and
/// at every name: in a release build, which the gates run beside the
/// scaling tests. A debug build compares after a fixed sample of checks per
/// sequence and at most `SAMPLED` names per buffer.
const EXHAUSTIVE: bool = !cfg!(debug_assertions);
const SAMPLED: usize = 16;

/// A client and a server driven one step at a time: after each step the
/// server has handled every message and published.
struct Live {
    opts: Options,
    client: Client,
    server: Server,
    published: BTreeMap<String, Vec<String>>,
    transcript: String,
    /// The checks so far.
    checks: usize,
    /// The checks after which a debug build compares navigation with a
    /// fresh server; a release build compares after every check.
    navigate: BTreeSet<usize>,
}

impl Live {
    fn new(opts: Options, client: Client) -> Self {
        let server = Server::new(opts.config.clone());
        Self {
            opts,
            client,
            server,
            published: BTreeMap::new(),
            transcript: String::new(),
            checks: 0,
            navigate: BTreeSet::new(),
        }
    }

    /// Hand the messages the client queued to the server, one by one, then
    /// let it publish.
    fn step(&mut self) {
        let input = std::mem::take(&mut self.client.input);
        let mut out = Vec::new();
        for msg in lsp::frames(&input) {
            let flow = self.server.handle(Ok(msg), &mut out).unwrap();
            assert_eq!(flow, serve::Flow::Continue);
        }
        self.server.publish(&mut out).unwrap();
        for msg in lsp::frames(&out) {
            lsp::render(&msg, &mut self.transcript, &mut self.published);
        }
    }

    fn check(&mut self, what: &str) {
        let differences = lsp::agreement(&self.opts, &self.client, &self.published);
        assert!(
            differences.is_empty(),
            "{what}: the published diagnostics differ from batch eval\n{}\ntranscript:\n{}",
            differences.join(""),
            self.transcript
        );
        let n = self.checks;
        self.checks += 1;
        if EXHAUSTIVE || self.navigate.contains(&n) {
            self.check_navigation(what);
        } else if self.navigate.contains(&(n + 1)) {
            // Build the index of references before the compared step, so
            // that the comparison sees it kept current across that step.
            self.references_at_start();
        }
    }

    /// A references request at the start of a buffer or project file,
    /// which builds the index of references at the first such request.
    fn references_at_start(&mut self) {
        let Some(part) = self.client.texts.keys().next().cloned() else {
            return;
        };
        let at = json!({"textDocument":{"uri":lsp::uri(&part)},"position":{"line":0,"character":0},"context":{"includeDeclaration":true}});
        let msg = json!({"jsonrpc":"2.0","id":"warm","method":"textDocument/references","params":at});
        self.server.handle(Ok(msg), &mut Vec::new()).unwrap();
    }

    /// Navigation after the edits equals that of a fresh server given the
    /// same texts: the occurrences of every file, and the references the
    /// server answers from its index at each occurrence of an open buffer.
    fn check_navigation(&mut self, what: &str) {
        // Project files as last saved.
        let mut config = self.opts.config.clone();
        for f in &mut config.files {
            let part = f.path.strip_prefix(lsp::ROOT).unwrap_or(&f.path);
            if let Some(saved) = self.client.saved.get(part) {
                f.text = saved.clone();
            }
        }
        let mut fresh = Server::new(config);
        let mut client = Client::default();
        client.initialize(self.client.init.clone());
        let mut order: Vec<&String> = self.client.joined.iter().collect();
        order.extend(self.client.open.iter().filter(|p| !self.client.joined.contains(p)));
        for part in order {
            if self.client.open.contains(part) {
                client.open(part, &self.client.texts[part]);
            }
        }
        let mut out = Vec::new();
        for msg in lsp::frames(&client.input) {
            fresh.handle(Ok(msg), &mut out).unwrap();
        }
        fresh.publish(&mut out).unwrap();
        let want = navigation(&fresh);
        assert_eq!(navigation(&self.server), want, "{what}: navigation differs from a fresh server");
        // References at every occurrence of each open buffer: the
        // occurrences of any file that share a target with it.
        let mut by_target: BTreeMap<&String, BTreeSet<(String, usize, usize)>> = BTreeMap::new();
        for (path, occurrences) in &want {
            for (range, _, targets) in occurrences {
                for t in targets {
                    by_target.entry(t).or_default().insert((path.clone(), range.0, range.1));
                }
            }
        }
        for part in self.client.open.clone() {
            let text = &self.client.texts[&part];
            let Some(occurrences) = want.get(&part) else {
                continue;
            };
            // A debug build asks at most `SAMPLED` evenly spread names.
            let stride = if EXHAUSTIVE { 1 } else { occurrences.len().div_ceil(SAMPLED).max(1) };
            for (range, _, targets) in occurrences.iter().step_by(stride) {
                let mut expected = BTreeSet::new();
                for t in targets {
                    for (path, start, end) in &by_target[t] {
                        let t = &self.client.texts[path];
                        expected.insert(json!({"uri":lsp::uri(path),"range":{"start":pos(t, *start),"end":pos(t, *end)}}).to_string());
                    }
                }
                let at = json!({"textDocument":{"uri":lsp::uri(&part)},"position":pos(text, range.0),"context":{"includeDeclaration":true}});
                let mut out = Vec::new();
                let msg = json!({"jsonrpc":"2.0","id":"refs","method":"textDocument/references","params":at});
                self.server.handle(Ok(msg), &mut out).unwrap();
                let reply = lsp::frames(&out).into_iter().find(|m| m["id"] == "refs").unwrap();
                let got: BTreeSet<String> = reply["result"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|v| v.to_string())
                    .collect();
                assert_eq!(got, expected, "{what}: references at {part} {range:?} of {targets:?}\n{text}\n{want:?}");
            }
        }
    }
}

/// The protocol position of a byte of a text.
fn pos(text: &str, byte: usize) -> Value {
    let (line, character) = lsp::position(text, byte);
    json!({"line":line,"character":character})
}

/// A file's occurrences as range, whether it is a defining name, and its
/// targets, each as the location of its defining name or else its
/// description.
type Occurrences = Vec<((usize, usize), bool, Vec<String>)>;

/// The occurrences of every file of a server, by path: what definition,
/// references and highlights answer from.
fn navigation(server: &Server) -> BTreeMap<String, Occurrences> {
    let session = server.session();
    // Project files have paths, buffers their URIs.
    let part = |id: downto::SourceId| -> Option<String> {
        let path = session.path(id)?;
        let path = path.strip_prefix("file://").unwrap_or(&path);
        path.strip_prefix(lsp::ROOT).map(str::to_owned)
    };
    let mut out: BTreeMap<String, Occurrences> = BTreeMap::new();
    for i in 0..1024 {
        let id = downto::SourceId(i);
        let (Some(name), Some(marks)) = (part(id), session.marks(id)) else {
            continue;
        };
        let list = out.entry(name).or_default();
        for o in &marks.occurrences {
            let targets = o
                .targets
                .iter()
                .map(|t| match (session.target_span(t), t) {
                    (Some(s), _) if part(s.source).is_some() => {
                        format!("{}@{}..{}", part(s.source).unwrap(), s.range.start, s.range.end)
                    }
                    (_, Target::Implicit(_, n)) => {
                        format!("{} #{n}", session.describe_target(t, ""))
                    }
                    _ => session.describe_target(t, ""),
                })
                .collect();
            list.push(((o.range.start, o.range.end), o.declaration, targets));
        }
        list.sort();
        list.dedup();
    }
    out
}

/// Byte offsets of the character boundaries of `text`.
fn boundaries(text: &str) -> Vec<usize> {
    text.char_indices()
        .map(|(i, _)| i)
        .chain([text.len()])
        .collect()
}

/// Edit `from` into `to` with a random split of ranged changes: the middle
/// where they differ is replaced by its first piece, and the other pieces
/// are inserted after it in order, or before it in reverse order. The
/// changes go out in one or more notifications.
fn split_edit(client: &mut Client, part: &str, to: &str, rng: &mut Rng) {
    let from = client.texts[part].clone();
    let mut prefix = from
        .bytes()
        .zip(to.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    // No position of the protocol lies between a carriage return and the line
    // feed after it, so no change starts, ends or is cut there.
    let inside_crlf = |t: &str, i: usize| i > 0 && t.as_bytes()[i - 1] == b'\r';
    while !from.is_char_boundary(prefix) || !to.is_char_boundary(prefix) || inside_crlf(&from, prefix) || inside_crlf(to, prefix) {
        prefix -= 1;
    }
    let mut suffix = from[prefix..]
        .bytes()
        .rev()
        .zip(to[prefix..].bytes().rev())
        .take_while(|(a, b)| a == b)
        .count();
    while !from.is_char_boundary(from.len() - suffix)
        || !to.is_char_boundary(to.len() - suffix)
        || (suffix > 0 && (inside_crlf(&from, from.len() - suffix) || inside_crlf(to, to.len() - suffix)))
    {
        suffix -= 1;
    }
    let middle = &to[prefix..to.len() - suffix];
    let cuts: Vec<usize> = boundaries(middle)
        .into_iter()
        .filter(|&i| !inside_crlf(middle, i))
        .collect();
    let mut points: Vec<usize> = (0..rng.below(4)).map(|_| cuts[rng.below(cuts.len())]).collect();
    points.extend([0, middle.len()]);
    points.sort();
    points.dedup();
    let pieces: Vec<&str> = points.windows(2).map(|w| &middle[w[0]..w[1]]).collect();
    let pieces = if pieces.is_empty() { vec![""] } else { pieces };
    // Byte ranges of the current text, in order.
    let mut text = from.clone();
    let mut changes: Vec<(usize, usize, String)> = Vec::new();
    let mut replace = |text: &mut String, start: usize, end: usize, new: &str| {
        changes.push((start, end, new.to_owned()));
        text.replace_range(start..end, new);
    };
    replace(&mut text, prefix, from.len() - suffix, pieces[0]);
    if rng.below(2) == 0 {
        let mut at = prefix + pieces[0].len();
        for piece in &pieces[1..] {
            replace(&mut text, at, at, piece);
            at += piece.len();
        }
    } else {
        // The first piece stays at the start: insert the others after it,
        // last first.
        let at = prefix + pieces[0].len();
        for piece in pieces[1..].iter().rev() {
            replace(&mut text, at, at, piece);
        }
    }
    assert_eq!(text, to);
    // Protocol positions of each change, on the text before it, and the
    // notifications they go out in.
    let mut current = from;
    let mut batch = Vec::new();
    for (start, end, new) in changes {
        batch.push((lsp::position(&current, start), lsp::position(&current, end), new.clone()));
        current.replace_range(start..end, &new);
        if rng.below(3) == 0 {
            client.edits(part, &std::mem::take(&mut batch));
        }
    }
    if !batch.is_empty() {
        client.edits(part, &batch);
    }
    assert_eq!(client.texts[part], to);
}

/// A text the next step aims at: a token-level mutation, an edit that
/// changes no declaration, a comment with characters outside ASCII and the
/// Basic Multilingual Plane, or the original text.
fn target(current: &str, original: &str, rng: &mut Rng) -> String {
    match rng.below(4) {
        0 => common::mutate::mutations(current, rng, 1).remove(0),
        1 => common::edits::body_edits(current, rng, 1)
            .pop()
            .unwrap_or_else(|| current.to_owned()),
        2 => {
            let lines: Vec<usize> = std::iter::once(0)
                .chain(current.match_indices('\n').map(|(i, _)| i + 1))
                .collect();
            let at = lines[rng.below(lines.len())];
            let mut t = current.to_owned();
            t.insert_str(at, if rng.below(2) == 0 { "-- \u{e9}\u{1f4a1} x\r\n" } else { "/*\u{e9}\u{1f4a1}*/ " });
            t
        }
        _ => original.to_owned(),
    }
}

/// One input: files as part, library and text.
type Input = (String, Vec<(String, String, String)>);

/// Open or load the files of an input, then edit one file at a time
/// through random splits, checking after each step that the server
/// publishes what a fresh batch eval of the same texts reports.
fn edits_agree_with_batch(input: &Input, seed: u64, steps: usize) {
    let (name, files) = input;
    let mut rng = Rng(seed | 1);
    let texts: BTreeMap<String, String> = files.iter().map(|(p, _, t)| (p.clone(), t.clone())).collect();
    // Some files are project files, the others buffers with their
    // libraries from the initialization options.
    let mut args = Vec::new();
    let mut buffers = Vec::new();
    for (part, library, _) in files {
        if rng.below(3) == 0 {
            args.push(format!("{library}={part}"));
        } else {
            buffers.push((part.clone(), library.clone()));
        }
    }
    let opts = lsp::options(&args, &texts).unwrap();
    let mut client = Client::default();
    for (part, _) in &opts.project {
        client.texts.insert(part.clone(), texts[part].clone());
        client.saved.insert(part.clone(), texts[part].clone());
    }
    let libraries: serde_json::Map<String, Value> = buffers
        .iter()
        .map(|(p, l)| (lsp::uri(p), json!(l)))
        .collect();
    client.initialize(json!({"initializationOptions":{"libraries":libraries}}));
    for (part, _) in &buffers {
        client.open(part, &texts[part]);
    }
    let mut live = Live::new(opts, client);
    // Navigation after one check drawn from the seed; after every check in
    // a release build.
    live.navigate = BTreeSet::from([seed as usize % (steps + 2)]);
    live.step();
    live.check(&format!("{name}: opened"));
    for step in 0..steps {
        let (part, _, original) = &files[rng.below(files.len())];
        if !live.client.open.contains(part) {
            // A project file is edited through a buffer.
            live.client.open(part, &live.client.texts[part].clone());
        }
        let to = target(&live.client.texts[part], original, &mut rng);
        split_edit(&mut live.client, part, &to, &mut rng);
        live.step();
        live.check(&format!("{name}: step {step} edits {part}"));
    }
    // Close every buffer: project files return to their texts on disk.
    let open: Vec<String> = live.client.open.iter().cloned().collect();
    for part in open {
        live.client.close(&part);
    }
    live.step();
    live.check(&format!("{name}: closed"));
}

/// Once a references request has built the index, an edit that adds a use
/// of a declaration in another file, then one that removes a use, leave
/// references equal to those of a fresh server: the index follows every
/// file checked since the last request.
#[test]
fn references_follow_edits_after_the_index_is_built() {
    let p = "package p is\n  constant k : integer := 1;\nend package;\n";
    let one = "package u is\n  constant c : integer := work.p.k;\nend package;\n";
    let two = "package u is\n  constant c : integer := work.p.k;\n  constant d : integer := work.p.k + c;\nend package;\n";
    let texts = BTreeMap::from([("p.vhd".to_owned(), p.to_owned()), ("u.vhd".to_owned(), one.to_owned())]);
    let opts = lsp::options(&["p.vhd".to_owned()], &texts).unwrap();
    let mut client = Client::default();
    client.texts.insert("p.vhd".to_owned(), p.to_owned());
    client.saved.insert("p.vhd".to_owned(), p.to_owned());
    client.initialize(json!({}));
    client.open("u.vhd", one);
    let mut live = Live::new(opts, client);
    live.step();
    live.references_at_start();
    for (what, text) in [("a use added", two), ("a use removed", one)] {
        live.client.replace("u.vhd", text);
        live.step();
        live.check_navigation(what);
    }
    // Several checks between two requests: each file they changed counts.
    live.client.open("p.vhd", p);
    for (file, text) in [
        ("u.vhd", two),
        ("p.vhd", "-- moved\npackage p is\n  constant k : integer := 1;\nend package;\n"),
        ("u.vhd", "\npackage u is\n  constant d : integer := work.p.k;\nend package;\n"),
    ] {
        live.client.replace(file, text);
        live.step();
    }
    live.check_navigation("three checks");
}

/// After any sequence of edits, split into random ranged changes, the
/// published diagnostics equal those of batch eval on the same texts: over
/// every corpus design and a sample of the lit fixtures of the analysing
/// stages.
#[test]
fn published_diagnostics_equal_batch_after_random_edits() {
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
    for stage in ["check", "units", "bind", "types", "exprs", "static", "eval", "elab"] {
        let mut paths = Vec::new();
        common::edits::lit_fixtures(&root.join(stage), &mut paths);
        paths.sort();
        // Every third fixture of each stage.
        for path in paths.iter().step_by(3) {
            let text = std::fs::read_to_string(path).unwrap();
            let parts = common::edits::fixture_parts(&text);
            if !parts.is_empty() {
                let name = path.strip_prefix(&root).unwrap().display().to_string();
                inputs.push((name, parts));
            }
        }
    }
    let seeds: Vec<(usize, &Input)> = inputs.iter().enumerate().collect();
    pool::map(
        &seeds,
        |(_, input)| input.0.clone(),
        || (),
        |_, (i, input)| edits_agree_with_batch(input, 0x5eed_0000 + *i as u64, 4),
    );
}

/// Random bytes, broken frames and well-framed messages of every shape the
/// server handles, with their fields swapped for values of other types,
/// never make it panic. Its output is always well-framed JSON-RPC 2.0: each
/// message a reply with exactly one of a result and an error, or a
/// publication of diagnostics.
#[test]
fn malformed_input_never_panics() {
    let valid = [
        json!({"id":0,"method":"initialize","params":{"initializationOptions":{"libraries":{"file:///a":"util"},"strict":true,"sync":"incremental"}}}),
        json!({"method":"initialized","params":{}}),
        json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///a","languageId":"vhdl","version":1,"text":"entity e is end; architecture a of e is begin end;\r\n-- \u{1f4a1}"}}}),
        json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///a","version":2},"contentChanges":[{"range":{"start":{"line":0,"character":3},"end":{"line":1,"character":2}},"text":"x\u{e9}"}]}}),
        json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///a","version":3},"contentChanges":[{"text":"package p is end;"}]}}),
        json!({"method":"textDocument/didSave","params":{"textDocument":{"uri":"file:///a"}}}),
        json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":"file:///a"}}}),
        json!({"id":"d","method":"textDocument/definition","params":{"textDocument":{"uri":"file:///a"},"position":{"line":0,"character":9}}}),
        json!({"method":"$/cancelRequest","params":{"id":"d"}}),
        json!({"id":9,"method":"shutdown"}),
        json!({"method":"exit"}),
    ];
    let odd = [
        json!(null),
        json!(-1),
        json!(4_294_967_296_u64),
        json!(1.5),
        json!("s"),
        json!([]),
        json!({}),
        json!(true),
        json!(i64::MIN),
    ];
    let frame = |body: &[u8]| {
        let mut v = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
        v.extend_from_slice(body);
        v
    };
    // Swap one value somewhere in a message for another of another type.
    fn perturb(v: &mut Value, rng: &mut Rng, odd: &[Value]) {
        match v {
            Value::Object(map) if !map.is_empty() && rng.below(4) != 0 => {
                let keys: Vec<String> = map.keys().cloned().collect();
                let key = &keys[rng.below(keys.len())];
                match rng.below(5) {
                    0 => {
                        map.remove(key);
                    }
                    1 => {
                        map.insert(key.clone(), odd[rng.below(odd.len())].clone());
                    }
                    _ => perturb(map.get_mut(key).unwrap(), rng, odd),
                }
            }
            Value::Array(items) if !items.is_empty() && rng.below(4) != 0 => {
                let i = rng.below(items.len());
                perturb(&mut items[i], rng, odd);
            }
            _ => *v = odd[rng.below(odd.len())].clone(),
        }
    }
    let cases: Vec<u64> = (1..=400).collect();
    pool::map(
        &cases,
        |seed| format!("seed {seed}"),
        || (),
        |_, &seed| {
            let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            let mut input = Vec::new();
            for _ in 0..1 + rng.below(12) {
                match rng.below(10) {
                    0 => {
                        let n = rng.below(40);
                        input.extend((0..n).map(|_| rng.next() as u8));
                    }
                    1 => {
                        let mut body = valid[rng.below(valid.len())].to_string().into_bytes();
                        body.truncate(rng.below(body.len() + 1));
                        input.extend(frame(&body));
                    }
                    2 => {
                        let body = valid[rng.below(valid.len())].to_string();
                        let mut f = frame(body.as_bytes());
                        f.truncate(rng.below(f.len() + 1));
                        input.extend(f);
                    }
                    _ => {
                        let mut msg = valid[rng.below(valid.len())].clone();
                        msg["jsonrpc"] = json!("2.0");
                        if rng.below(3) != 0 {
                            perturb(&mut msg, &mut rng, &odd);
                        }
                        input.extend(frame(msg.to_string().as_bytes()));
                    }
                }
            }
            let mut server = Server::new(Config::default());
            let mut out = Vec::new();
            let _ = serve::run_queued(&mut server, &input, &mut out);
            for msg in lsp::frames(&out) {
                assert_eq!(msg["jsonrpc"], "2.0", "{msg}");
                if msg.get("method").is_none() {
                    assert!(msg.get("result").is_some() != msg.get("error").is_some(), "{msg}");
                } else {
                    assert_eq!(msg["method"], "textDocument/publishDiagnostics", "{msg}");
                }
            }
        },
    );
}

/// Units of one package each, `count` of them in files of their own, and
/// an entity that uses the first.
fn packages(count: usize) -> Vec<ProjectFile> {
    let mut files: Vec<ProjectFile> = (0..count)
        .map(|i| ProjectFile {
            library: "work".to_owned(),
            path: format!("/work/p{i}.vhd"),
            text: format!(
                "package p{i} is\n  constant k : integer := {i};\n  function f (x : integer) return integer;\nend;\n\
                 package body p{i} is\n  function f (x : integer) return integer is\n  begin\n    return x + k;\n  end;\nend;\n"
            ),
        })
        .collect();
    files.push(ProjectFile {
        library: "work".to_owned(),
        path: "/work/top.vhd".to_owned(),
        text: "use work.p0.all;\nentity top is\n  constant c : integer := f(1);\nend;\n".to_owned(),
    });
    files
}

/// The query executions and the publishing work of one edit of the last
/// package's body, with `count` packages in the project, after the server
/// published once.
fn work_of_one_edit(count: usize) -> (BTreeMap<&'static str, usize>, serve::Work) {
    let mut server = Server::new(Config {
        files: packages(count),
        ..Config::default()
    });
    let last = format!("file:///work/p{}.vhd", count - 1);
    let mut client = Client::default();
    client.initialize(json!({}));
    client.send(json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":last,"languageId":"vhdl","version":1,"text":packages(count)[count - 1].text}}}));
    let mut out = Vec::new();
    for msg in lsp::frames(&client.input) {
        server.handle(Ok(msg), &mut out).unwrap();
    }
    server.publish(&mut out).unwrap();
    let analyses = server.analyses();
    let before = server.work();
    // Every project file was checked once, and the entity's call reported.
    assert_eq!(before.checked, count + 1, "{before:?}");
    server.session().take_executions();
    // An edit inside the body of the last package: `x + k` becomes `x - k`.
    let edit = json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":last,"version":2},"contentChanges":[{"range":{"start":{"line":7,"character":13},"end":{"line":7,"character":14}},"text":"-"}]}});
    out.clear();
    server.handle(Ok(edit), &mut out).unwrap();
    server.publish(&mut out).unwrap();
    assert_eq!(server.analyses(), analyses + 1);
    let after = server.work();
    let work = serve::Work {
        checked: after.checked - before.checked,
        rendered: after.rendered - before.rendered,
        diagnostics: after.diagnostics - before.diagnostics,
    };
    // Only the edited buffer is published again.
    assert_eq!(lsp::frames(&out).len(), 1);
    (server.session().take_executions(), work)
}

/// An edit costs the same work however large the project: with 32, 256
/// and 1024 unrelated packages, one edit inside a package body executes
/// the same queries, checks the same files and renders the same
/// diagnostics, counted rather than timed. Only the edited file is checked
/// and rendered, and its units analysed again.
#[test]
fn an_edit_reanalyses_only_its_own_units() {
    let (small, small_work) = work_of_one_edit(32);
    for count in [256, 1024] {
        let (large, large_work) = work_of_one_edit(count);
        assert_eq!(small, large, "with 32 packages {small:?}, with {count} {large:?}");
        assert_eq!(small_work, large_work, "with 32 packages and with {count}");
    }
    // One file parsed again, its two units lowered again, its diagnostics
    // assembled again from those of its units.
    assert_eq!(small.get("parse"), Some(&1), "{small:?}");
    assert!(small.get("lower_unit").copied().unwrap_or(0) <= 2, "{small:?}");
    assert_eq!(small.get("file diagnostics"), Some(&1), "{small:?}");
    assert!(small.get("unit diagnostics").copied().unwrap_or(0) <= 2, "{small:?}");
    // Nothing walks every unit: neither the index report, nor the graph.
    for walk in ["report", "structure", "cycles", "cycle notes", "shared paths"] {
        assert_eq!(small.get(walk), None, "{walk}: {small:?}");
    }
    assert_eq!(small_work.checked, 1, "{small_work:?}");
    assert_eq!(small_work.rendered, 1, "{small_work:?}");
}

/// The query executions of an edit of the last package's body, once the
/// server indexed references, and of navigation requests at the body's use
/// of the package's constant, with `count` packages in the project; and
/// the replies.
fn work_of_requests(count: usize) -> (BTreeMap<&'static str, usize>, Vec<Value>) {
    let mut server = Server::new(Config {
        files: packages(count),
        ..Config::default()
    });
    let last = format!("file:///work/p{}.vhd", count - 1);
    let mut client = Client::default();
    client.initialize(json!({}));
    client.send(json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":last,"languageId":"vhdl","version":1,"text":packages(count)[count - 1].text}}}));
    // A first request for references builds the index over the project,
    // once; the request after the edit reads the edited file anew.
    client.send(json!({"id":"index","method":"textDocument/references","params":{"textDocument":{"uri":last},"position":{"line":7,"character":15},"context":{"includeDeclaration":true}}}));
    let mut out = Vec::new();
    for msg in lsp::frames(&std::mem::take(&mut client.input)) {
        server.handle(Ok(msg), &mut out).unwrap();
    }
    server.publish(&mut out).unwrap();
    server.session().take_executions();
    // The edit, then the requests.
    client.send(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":last,"version":2},"contentChanges":[{"range":{"start":{"line":7,"character":13},"end":{"line":7,"character":14}},"text":"-"}]}}));
    for msg in lsp::frames(&client.input) {
        server.handle(Ok(msg), &mut out).unwrap();
    }
    server.publish(&mut out).unwrap();
    // `k` in `return x - k;`.
    let at = json!({"textDocument":{"uri":last},"position":{"line":7,"character":15}});
    let mut refs = at.clone();
    refs["context"] = json!({"includeDeclaration":true});
    let requests = [
        ("textDocument/definition", at.clone()),
        ("textDocument/references", refs),
        ("textDocument/documentHighlight", at.clone()),
        ("textDocument/hover", at),
        ("textDocument/documentSymbol", json!({"textDocument":{"uri":last}})),
    ];
    let mut replies = Vec::new();
    for (i, (method, params)) in requests.into_iter().enumerate() {
        out.clear();
        let msg = json!({"jsonrpc":"2.0","id":i,"method":method,"params":params});
        server.handle(Ok(msg), &mut out).unwrap();
        let reply = lsp::frames(&out).into_iter().find(|m| m["id"] == i).unwrap();
        replies.push(reply["result"].clone());
    }
    (server.session().take_executions(), replies)
}

/// A navigation request costs the same however large the project: with 32,
/// 256 and 1024 unrelated packages, definition, references, highlights,
/// hover and document symbols, and the edit before them, execute the same
/// queries, counted rather than timed, and find the same locations.
#[test]
fn a_navigation_request_reads_only_its_own_units() {
    let (small, small_replies) = work_of_requests(32);
    for count in [256, 1024] {
        let (large, large_replies) = work_of_requests(count);
        assert_eq!(small, large, "with 32 packages {small:?}, with {count} {large:?}");
        let rename = |v: &Value| v.to_string().replace(&format!("p{}.vhd", count - 1), "p31.vhd");
        // Locations agree; hover and symbols name the package.
        let large: Vec<String> = large_replies[..3].iter().map(rename).collect();
        let small: Vec<String> = small_replies[..3].iter().map(|v| v.to_string()).collect();
        assert_eq!(small, large);
    }
    // The answers are those of the edited text: the constant's declaration
    // and its use.
    assert_eq!(small_replies[0]["range"]["start"], json!({"line":1,"character":11}));
    assert_eq!(small_replies[1].as_array().map(Vec::len), Some(2));
    // Nothing walks every unit.
    for walk in ["report", "structure", "cycles", "file symbols"] {
        assert!(small.get(walk).copied().unwrap_or(0) <= 1, "{walk}: {small:?}");
    }
}

/// A burst of queued changes to several files is analysed once, after the
/// last of them.
#[test]
fn queued_changes_to_several_files_are_analysed_once() {
    let mut client = Client::default();
    client.initialize(json!({}));
    let parts = ["a.vhd", "b.vhd", "c.vhd"];
    for (i, part) in parts.iter().enumerate() {
        client.open(part, &format!("package p{i} is end;\n"));
    }
    let mut server = Server::new(Config::default());
    let mut out = Vec::new();
    serve::run_queued(&mut server, &std::mem::take(&mut client.input), &mut out).unwrap();
    let analyses = server.analyses();
    for round in 0..10 {
        for part in parts {
            client.edits(part, &[((0, 0), (0, 0), format!("-- {round}\n"))]);
        }
    }
    let mut out = Vec::new();
    serve::run_queued(&mut server, &client.input, &mut out).unwrap();
    assert_eq!(server.analyses(), analyses + 1);
    // One publication per buffer, with the last version.
    let published: Vec<Value> = lsp::frames(&out);
    assert_eq!(published.len(), 3, "{published:?}");
    for msg in &published {
        assert_eq!(msg["params"]["version"], 11, "{msg}");
    }
}

/// Queued changes are analysed once, after the last of them, however many
/// there are; a request between them makes the server publish first.
#[test]
fn queued_changes_are_analysed_once() {
    let count = |changes: usize, request_between: bool| {
        let mut client = Client::default();
        client.initialize(json!({}));
        client.open("a.vhd", "entity e is end;\n");
        for i in 0..changes {
            client.edits("a.vhd", &[((0, 0), (0, 0), format!("-- {i}\n"))]);
            if request_between && i == changes / 2 {
                client.send(json!({"id":1,"method":"textDocument/definition","params":{"textDocument":{"uri":lsp::uri("a.vhd")},"position":{"line":0,"character":0}}}));
            }
        }
        let mut server = Server::new(Config::default());
        let mut out = Vec::new();
        serve::run_queued(&mut server, &client.input, &mut out).unwrap();
        server.analyses()
    };
    // The open is coalesced with the changes after it.
    assert_eq!(count(1, false), 1);
    assert_eq!(count(50, false), 1);
    assert_eq!(count(50, true), 2);
}

/// The stream reader of `run` and the queued runner agree on a session
/// whose messages leave nothing to coalesce.
#[test]
fn the_stream_reader_serves_like_the_queue() {
    let mut client = Client::default();
    client.initialize(json!({}));
    client.open("a.vhd", "entity e is end; architecture a of e is signal s : integer := 1 + ; begin end;");
    client.send(json!({"id":1,"method":"shutdown"}));
    client.send(json!({"method":"exit"}));
    let mut queued = Vec::new();
    let status = serve::run_queued(&mut Server::new(Config::default()), &client.input, &mut queued).unwrap();
    let mut streamed = Vec::new();
    let streamed_status = serve::run(Config::default(), std::io::Cursor::new(client.input.clone()), &mut streamed).unwrap();
    assert_eq!((status, streamed_status), (0, 0));
    assert_eq!(lsp::frames(&queued), lsp::frames(&streamed));
    assert!(String::from_utf8_lossy(&queued).contains("DT0101"));
}

/// `downto lsp` takes the options and files of the batch actions: a
/// project file's diagnostics are published when the client is initialized.
#[test]
fn the_command_line_names_the_project() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let dir = std::env::temp_dir().join(format!("downto-serve-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("t.vhd");
    std::fs::write(&file, "package p is\n  procedure q (t : time := now);\nend package;\n").unwrap();
    let run = |args: &[&str]| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_downto"))
            .arg("lsp")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut client = Client::default();
        client.initialize(json!({}));
        client.send(json!({"id":1,"method":"shutdown"}));
        client.send(json!({"method":"exit"}));
        // A usage error ends the server before it reads its input.
        let _ = child.stdin.take().unwrap().write_all(&client.input);
        let out = child.wait_with_output().unwrap();
        (out.status.code(), lsp::frames(&out.stdout), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let path = file.to_str().unwrap();
    let (status, messages, _) = run(&["--strict", &format!("mylib={path}")]);
    assert_eq!(status, Some(0));
    let publish = messages
        .iter()
        .find(|m| m["method"] == "textDocument/publishDiagnostics")
        .expect("the project file is published");
    let canonical = std::fs::canonicalize(&file).unwrap();
    assert_eq!(publish["params"]["uri"], serve::file_uri(canonical.to_str().unwrap()));
    let d = &publish["params"]["diagnostics"][0];
    assert_eq!((d["code"].as_str(), d["severity"].as_u64()), (Some("DT0902"), Some(1)));
    let (status, _, stderr) = run(&["--bogus"]);
    assert_eq!(status, Some(2));
    assert!(stderr.contains("unknown option --bogus"), "{stderr}");
    let (status, _, stderr) = run(&["--assume-lib", "ieee", path]);
    assert_eq!(status, Some(2));
    assert!(stderr.contains("bundled library"), "{stderr}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// File URIs round-trip through percent-encoding.
#[test]
fn file_uris_round_trip() {
    for path in ["/w/a b.vhd", "/w/\u{e9}t\u{e9}/x%y.vhd", "/plain/a-b_c.d~e"] {
        let uri = serve::file_uri(path);
        assert!(uri.is_ascii(), "{uri}");
        assert_eq!(serve::uri_path(&uri).as_deref(), Some(path));
    }
    assert_eq!(serve::uri_path("file:///c%3A/x.vhd").as_deref(), Some("c:/x.vhd"));
    assert_eq!(serve::uri_path("untitled:a"), None);
    assert_eq!(serve::uri_path("file:///bad%zz"), None);
    assert_eq!(serve::uri_path("file:///bad%f"), None);
}

/// Windows paths: with a drive letter, plain or verbatim, and UNC.
#[test]
fn windows_paths_have_file_uris() {
    for (path, uri, back) in [
        (r"C:\w\a b.vhd", "file:///C:/w/a%20b.vhd", "C:/w/a b.vhd"),
        (r"\\?\C:\w\x.vhd", "file:///C:/w/x.vhd", "C:/w/x.vhd"),
        (r"\\?\UNC\srv\share\x.vhd", "file://srv/share/x.vhd", "//srv/share/x.vhd"),
        (r"\\srv\share\x.vhd", "file://srv/share/x.vhd", "//srv/share/x.vhd"),
    ] {
        assert_eq!(serve::file_uri(path), uri, "{path}");
        assert_eq!(serve::uri_path(uri).as_deref(), Some(back), "{uri}");
    }
    assert_eq!(serve::uri_path("file://srv"), None);
}

/// Each host file's diagnostics from the memoised per-file path equal, in
/// order, those batch eval lists with the file's path, the paths of the
/// input being distinct; the ranges of some lie in other files.
fn file_diagnostics_match(session: &downto::api::Session, paths: &[&str], what: &str) {
    let per_file: Vec<_> = (0..paths.len())
        .map(|i| session.file_diagnostics(downto::SourceId(i as u32)))
        .collect();
    let mut batch: BTreeMap<String, Vec<downto::api::Diagnostic>> = BTreeMap::new();
    for (path, d) in session.eval(false).exprs.types.diagnostics {
        batch.entry(path.to_string()).or_default().push(d);
    }
    for (i, got) in per_file.iter().enumerate() {
        let want = batch.remove(paths[i]).unwrap_or_default();
        assert_eq!(**got, want, "{what}: file {i}");
    }
}

/// [`downto::api::Session::file_diagnostics`] equals batch eval file by file
/// in both modes: over every corpus design, every lit fixture of the
/// analysing stages and every reject case with its twin, each loaded and
/// then edited once, by a token mutation or an edit inside a body.
#[test]
fn file_diagnostics_equal_batch_eval() {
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
    for stage in ["check", "units", "bind", "types", "exprs", "static", "eval", "elab", "serve"] {
        let mut paths = Vec::new();
        common::edits::lit_fixtures(&root.join(stage), &mut paths);
        paths.sort();
        for path in &paths {
            let text = std::fs::read_to_string(path).unwrap();
            let mut parts = common::edits::fixture_parts(&text);
            if parts.is_empty() {
                parts.push(("input.vhd".to_owned(), "work".to_owned(), text));
            }
            inputs.push((path.strip_prefix(&root).unwrap().display().to_string(), parts));
        }
    }
    let files_of = |files: &[downto_testdata::File]| -> Vec<(String, String, String)> {
        files
            .iter()
            .map(|f| (f.path.clone(), f.library.clone(), f.text.clone()))
            .collect()
    };
    for case in common::reject::cases().into_iter().chain(common::reject::disputed()) {
        inputs.push((format!("reject/{}", case.name), files_of(&case.files)));
    }
    for (name, twin) in common::reject::twins() {
        inputs.push((format!("reject/{name} twin"), files_of(&twin.files)));
    }
    let seeds: Vec<(usize, &Input)> = inputs.iter().enumerate().collect();
    pool::map(
        &seeds,
        |(_, input)| input.0.clone(),
        || (),
        |_, (i, (name, files))| {
            let mut rng = Rng((0xf11e_0000 + *i as u64) | 1);
            let paths: Vec<&str> = files.iter().map(|(path, _, _)| path.as_str()).collect();
            for strict in [false, true] {
                let mut session = downto::api::Session::default();
                session.set_strict(strict);
                for (n, (path, library, text)) in files.iter().enumerate() {
                    session.set_file(downto::SourceId(n as u32), path, library, text.as_str());
                }
                file_diagnostics_match(&session, &paths, &format!("{name} strict {strict}"));
                let n = rng.below(files.len());
                let (path, library, text) = &files[n];
                let edited = if rng.below(2) == 0 {
                    common::mutate::mutations(text, &mut rng, 1).remove(0)
                } else {
                    common::edits::body_edits(text, &mut rng, 1)
                        .pop()
                        .unwrap_or_else(|| format!("{text}\n-- edited\n"))
                };
                session.set_file(downto::SourceId(n as u32), path, library, edited);
                file_diagnostics_match(&session, &paths, &format!("{name} strict {strict} after editing {path}"));
            }
        },
    );
}

/// Files whose names denote other units as other files change: each `@`
/// is a one-letter name the test renames, with the letters it may take.
/// Renaming the constant of p.vhd, which a.vhd and b.vhd see through `use
/// work.p.all`, makes a prefix there denote a package, or no longer; the
/// packages of g.vhd and h.vhd change their names and those of their
/// constants. A file analysed again because another changed thus starts or
/// stops using units it did not use or used before.
const SHIFTS: &[(&str, &str, &[&str])] = &[
    (
        "a.vhd",
        "use work.all; use work.p.all; entity a is end; architecture rtl of a is constant k1 : integer := @.@; constant k2 : integer := @.@; begin end;",
        &["ghq", "cd", "ghq", "cd"],
    ),
    (
        "p.vhd",
        "package p is type r is record c : integer; d : integer; end record; constant @ : r := (c => 1, d => 2); end;",
        &["gh"],
    ),
    ("g.vhd", "package @ is constant @ : integer := 2; end;", &["ghq", "cd"]),
    ("h.vhd", "package @ is constant @ : integer := -3; end;", &["ghq", "cd"]),
    (
        "b.vhd",
        "use work.all; use work.p.all; package b is constant e : natural := @.@; end;",
        &["ghq", "cd"],
    ),
];

/// Random renames of the names in [`SHIFTS`], each published and compared
/// with batch eval: the diagnostics of a file whose names come to denote
/// other units follow the edits of those units.
#[test]
fn published_diagnostics_follow_name_resolution_shifts() {
    let seeds: Vec<u64> = (0..128).collect();
    pool::map(
        &seeds,
        |seed| format!("seed {seed}"),
        || (),
        |_, seed| {
            let mut rng = Rng((0x5_41f7_0000 + seed).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            // The text of each file and the offsets of its names.
            let mut texts = BTreeMap::new();
            let mut slots: Vec<(&str, usize, &str)> = Vec::new();
            for (part, template, pools) in SHIFTS {
                let mut text = String::new();
                let mut pools = pools.iter();
                for (i, piece) in template.split('@').enumerate() {
                    if i > 0 {
                        let pool = pools.next().unwrap();
                        slots.push((part, text.len(), pool));
                        text.push(pool.as_bytes()[0] as char);
                    }
                    text.push_str(piece);
                }
                texts.insert(part.to_string(), text);
            }
            let args: Vec<String> = SHIFTS.iter().map(|(p, _, _)| p.to_string()).collect();
            let opts = lsp::options(&args, &texts).unwrap();
            let mut client = Client::default();
            for (part, text) in &texts {
                client.texts.insert(part.clone(), text.clone());
                client.saved.insert(part.clone(), text.clone());
            }
            client.initialize(json!({}));
            let mut live = Live::new(opts, client);
            live.navigate = BTreeSet::from([*seed as usize % 25]);
            live.step();
            live.check(&format!("seed {seed}: initial"));
            let mut log = Vec::new();
            for step in 0..24 {
                // Mostly the constants of p.vhd, g.vhd and h.vhd: renaming a
                // package changes the units of its file, after which every file
                // is checked anew.
                let (part, at, pool) = match rng.below(10) {
                    0..4 => slots[4],
                    4..6 => slots[6],
                    6..8 => slots[8],
                    8 => slots[5 + 2 * rng.below(2)],
                    _ => slots[rng.below(slots.len())],
                };
                let letter = pool.as_bytes()[rng.below(pool.len())] as char;
                if !live.client.open.contains(part) {
                    live.client.open(part, &live.client.texts[part].clone());
                }
                live.client.edits(part, &[((0, at), (0, at + 1), letter.to_string())]);
                log.push(format!("{part} {at} {letter}"));
                // Mostly saved and closed at once, as an editor saves a
                // change to disk: an open buffer is checked at every
                // publication, which would hide what the edits of other
                // files do to it.
                if rng.below(4) != 0 {
                    let text = live.client.texts[part].clone();
                    live.client.saved.insert(part.to_owned(), text);
                    live.client.send(json!({"method":"textDocument/didSave","params":{"textDocument":{"uri":lsp::uri(part)}}}));
                    live.client.close(part);
                    log.push(format!("save and close {part}"));
                }
                live.step();
                live.check(&format!("seed {seed}: step {step} after {log:?}"));
            }
        },
    );
}

