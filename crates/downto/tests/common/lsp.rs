//! A scripted client of the language server and the transcript it prints,
//! for the `serve` lit fixtures and the server's Rust tests.
//!
//! A script is one command per line; lines starting with `--` and blank
//! lines are skipped. Parts are the files of a fixture, opened under the URI
//! `file:///work/PART`. Positions are `LINE:CHARACTER`, zero-based, in UTF-16
//! code units, as the protocol counts them.
//!
//! | Command | Sends |
//! |---|---|
//! | `initialize [PARAMS]` | `initialize` with id `"init"`, then `initialized` |
//! | `open PART` | `didOpen` with the part's text, version 1 |
//! | `edit PART L:C L:C TEXT` | `didChange` replacing the range by the JSON string TEXT |
//! | `edits PART L:C L:C TEXT ; L:C L:C TEXT ...` | one `didChange` with several ranged changes |
//! | `replace PART OTHER` | `didChange` with the whole text of part OTHER |
//! | `stale PART TEXT` | `didChange` with a full JSON string TEXT and the current version |
//! | `save PART` / `close PART` | `didSave` / `didClose` |
//! | `request ID METHOD [PARAMS]` | a request; ID is JSON |
//! | `cancel ID` | `$/cancelRequest` for the JSON ID |
//! | `send JSON` | the message as written, with `"jsonrpc":"2.0"` added when absent |
//! | `frame JSON-STRING` | the decoded string as raw bytes, framing included |
//!
//! The server reads every message before it handles the first, as when a
//! client writes faster than the server analyses. Its arguments after the
//! script are those of `downto lsp`, with parts for paths.
//!
//! The transcript prints each publication as `publish PART [vN]` and one
//! line per diagnostic (`L:C-L:C SEVERITY CODE MESSAGE`, notes indented
//! below as `note PART L:C-L:C TEXT`), or `publish PART [vN] none`; each
//! reply as `reply ID RESULT` or `error ID CODE MESSAGE`; any other message
//! as `message JSON`. Then `status N`, the server's exit status, or
//! `failed KIND` for a framing error. Last, it compares the diagnostics
//! last published for each file of the project with those of a fresh batch
//! `eval` of the final texts and prints `batch agrees` or each difference.
#![allow(dead_code)]
use downto::api::{self, StdLibraries};
use downto::serve::{self, Config, ProjectFile, Server};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const ROOT: &str = "/work/";

pub fn uri(part: &str) -> String {
    format!("file://{ROOT}{part}")
}

fn part_of(uri: &str) -> String {
    uri.strip_prefix("file:///work/").unwrap_or(uri).to_owned()
}

/// The byte offset of a protocol position, walking the whole text: an
/// implementation independent of the server's line index.
pub fn offset(text: &str, line: usize, character: usize) -> usize {
    let mut current = 0;
    let mut chars = text.char_indices().peekable();
    // Find the start of the line.
    while current < line {
        let Some((_, c)) = chars.next() else {
            return text.len();
        };
        if c == '\n' || (c == '\r' && chars.peek().is_none_or(|&(_, n)| n != '\n')) {
            current += 1;
        }
    }
    let mut units = 0;
    for (i, c) in chars {
        if c == '\n' || c == '\r' {
            return i;
        }
        units += c.len_utf16();
        if units > character {
            return i;
        }
    }
    text.len()
}

/// The protocol position of a byte offset, walking the whole text.
pub fn position(text: &str, byte: usize) -> (usize, usize) {
    let (mut line, mut units) = (0, 0);
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if i >= byte {
            break;
        }
        if c == '\n' || (c == '\r' && chars.peek().is_none_or(|&(_, n)| n != '\n')) {
            line += 1;
            units = 0;
        } else if c != '\r' {
            units += c.len_utf16();
        }
    }
    (line, units)
}

fn parse_position(s: &str) -> Result<(usize, usize), String> {
    let (l, c) = s
        .split_once(':')
        .ok_or_else(|| format!("bad position {s}"))?;
    Ok((
        l.parse().map_err(|_| format!("bad line {l}"))?,
        c.parse().map_err(|_| format!("bad character {c}"))?,
    ))
}

fn json_arg(s: &str) -> Result<Value, String> {
    serde_json::from_str(s.trim()).map_err(|e| format!("bad JSON {s}: {e}"))
}

/// The options of `downto lsp`, with parts for paths.
pub struct Options {
    pub config: Config,
    /// The library of each project part.
    pub project: Vec<(String, String)>,
}

pub fn options(args: &[String], files: &BTreeMap<String, String>) -> Result<Options, String> {
    let mut config = Config::default();
    let mut project = Vec::new();
    for arg in args {
        if arg == "--strict" {
            config.strict = true;
        } else if arg == "--std=none" {
            config.std = StdLibraries::None;
        } else if let Some(lib) = arg.strip_prefix("--assume-lib=") {
            config.external_libraries.push(lib.to_owned());
        } else if arg.starts_with('-') {
            return Err(format!("unknown option {arg}"));
        } else {
            let (lib, part) = match arg.split_once('=') {
                Some((lib, part)) => (lib.to_ascii_lowercase(), part),
                None => ("work".to_owned(), arg.as_str()),
            };
            let text = files.get(part).ok_or_else(|| format!("no part {part}"))?;
            config.files.push(ProjectFile {
                library: lib.clone(),
                path: format!("{ROOT}{part}"),
                text: text.clone(),
            });
            project.push((part.to_owned(), lib));
        }
    }
    Ok(Options { config, project })
}

/// A ranged change: start and end as line and character, and the new text.
pub type Change = ((usize, usize), (usize, usize), String);

/// What the client knows: the current text of each file it opened or the
/// project holds, which it tracks itself.
#[derive(Default)]
pub struct Client {
    pub input: Vec<u8>,
    pub texts: BTreeMap<String, String>,
    pub saved: BTreeMap<String, String>,
    pub open: BTreeSet<String>,
    pub versions: BTreeMap<String, i32>,
    pub init: Value,
    /// The parts opened and not closed since, in the order they were
    /// first opened; those outside the project joined it in this order.
    pub joined: Vec<String>,
}

impl Client {
    pub fn send(&mut self, mut msg: Value) {
        if msg.get("jsonrpc").is_none() {
            msg["jsonrpc"] = json!("2.0");
        }
        let body = msg.to_string();
        self.input
            .extend(format!("Content-Length: {}\r\n\r\n{body}", body.len()).bytes());
    }

    pub fn initialize(&mut self, params: Value) {
        self.init = params.clone();
        self.send(json!({"id":"init","method":"initialize","params":params}));
        self.send(json!({"method":"initialized","params":{}}));
    }

    pub fn open(&mut self, part: &str, text: &str) {
        self.versions.insert(part.to_owned(), 1);
        self.open.insert(part.to_owned());
        if !self.joined.iter().any(|p| p == part) {
            self.joined.push(part.to_owned());
        }
        self.texts.insert(part.to_owned(), text.to_owned());
        self.send(json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri(part),"languageId":"vhdl","version":1,"text":text}}}));
    }

    fn next_version(&mut self, part: &str) -> i32 {
        let v = self.versions.entry(part.to_owned()).or_insert(0);
        *v += 1;
        *v
    }

    /// One `didChange` of ranged changes, each applied to the text the
    /// previous one left.
    pub fn edits(&mut self, part: &str, changes: &[Change]) {
        let version = self.next_version(part);
        let text = self.texts.entry(part.to_owned()).or_default();
        let mut sent = Vec::new();
        for ((sl, sc), (el, ec), new) in changes {
            let start = offset(text, *sl, *sc);
            let end = offset(text, *el, *ec).max(start);
            text.replace_range(start..end, new);
            sent.push(json!({"range":{"start":{"line":sl,"character":sc},"end":{"line":el,"character":ec}},"text":new}));
        }
        self.send(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri(part),"version":version},"contentChanges":sent}}));
    }

    pub fn replace(&mut self, part: &str, text: &str) {
        let version = self.next_version(part);
        self.texts.insert(part.to_owned(), text.to_owned());
        self.send(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri(part),"version":version},"contentChanges":[{"text":text}]}}));
    }

    pub fn close(&mut self, part: &str) {
        self.open.remove(part);
        if let Some(saved) = self.saved.get(part) {
            self.texts.insert(part.to_owned(), saved.clone());
        } else {
            self.texts.remove(part);
            self.joined.retain(|p| p != part);
        }
        self.send(
            json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":uri(part)}}}),
        );
    }
}

/// Run a script and print its transcript; `Err` for a malformed script. The
/// boolean is whether the batch agrees.
pub fn drive(
    script: &str,
    args: &[String],
    files: &BTreeMap<String, String>,
) -> Result<(String, bool), String> {
    let opts = options(args, files)?;
    let mut client = Client::default();
    for (part, _) in &opts.project {
        client.texts.insert(part.clone(), files[part].clone());
        client.saved.insert(part.clone(), files[part].clone());
    }
    let text_of = |part: &str| {
        files
            .get(part)
            .cloned()
            .ok_or_else(|| format!("no part {part}"))
    };
    for line in script.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("--") {
            continue;
        }
        let (command, rest) = line.split_once(' ').unwrap_or((line, ""));
        let mut words = rest.split_whitespace();
        let mut word = |what: &str| {
            words
                .next()
                .ok_or_else(|| format!("{command} needs {what}"))
        };
        match command {
            "initialize" => {
                let params = if rest.trim().is_empty() {
                    json!({})
                } else {
                    json_arg(rest)?
                };
                client.initialize(params);
            }
            "open" => {
                let part = word("a part")?;
                client.open(part, &text_of(part)?);
            }
            "edit" | "edits" => {
                let (part, rest) = rest.trim().split_once(' ').ok_or("edit needs a part")?;
                let mut changes = Vec::new();
                for change in rest.split(" ; ") {
                    let mut it = change.trim().splitn(3, ' ');
                    let start = parse_position(it.next().ok_or("edit needs a start")?)?;
                    let end = parse_position(it.next().ok_or("edit needs an end")?)?;
                    let text = json_arg(it.next().ok_or("edit needs a text")?)?;
                    let text = text.as_str().ok_or("edit needs a JSON string")?.to_owned();
                    changes.push((start, end, text));
                }
                client.edits(part, &changes);
            }
            "replace" => {
                let part = word("a part")?;
                let other = word("a part")?;
                client.replace(part, &text_of(other)?);
            }
            "stale" => {
                let (part, text) = rest.trim().split_once(' ').ok_or("stale needs a part")?;
                let text = json_arg(text)?;
                let version = client.versions.get(part).copied().unwrap_or(0);
                client.send(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri(part),"version":version},"contentChanges":[{"text":text}]}}));
            }
            "save" => {
                let part = word("a part")?;
                if client.saved.contains_key(part) {
                    let text = client.texts[part].clone();
                    client.saved.insert(part.to_owned(), text);
                }
                client.send(json!({"method":"textDocument/didSave","params":{"textDocument":{"uri":uri(part)}}}));
            }
            "close" => {
                let part = word("a part")?;
                client.close(part);
            }
            "request" => {
                let mut it = rest.trim().splitn(3, ' ');
                let id = json_arg(it.next().ok_or("request needs an id")?)?;
                let method = it.next().ok_or("request needs a method")?;
                let params = it.next().map(json_arg).transpose()?;
                let mut msg = json!({"id":id,"method":method});
                if let Some(p) = params {
                    msg["params"] = p;
                }
                client.send(msg);
            }
            "cancel" => {
                let id = json_arg(rest)?;
                client.send(json!({"method":"$/cancelRequest","params":{"id":id}}));
            }
            "send" => client.send(json_arg(rest)?),
            "frame" => {
                let raw = json_arg(rest)?;
                client
                    .input
                    .extend(raw.as_str().ok_or("frame needs a JSON string")?.bytes());
            }
            other => return Err(format!("unknown command {other}")),
        }
    }
    let mut server = Server::new(opts.config.clone());
    let mut out = Vec::new();
    let status = serve::run_queued(&mut server, &client.input, &mut out);
    let messages = frames(&out);
    let mut transcript = String::new();
    let mut published: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for msg in &messages {
        render(msg, &mut transcript, &mut published);
    }
    match status {
        Ok(status) => transcript.push_str(&format!("status {status}\n")),
        Err(e) => transcript.push_str(&format!("failed {:?}\n", e.kind())),
    }
    let differences = agreement(&opts, &client, &published);
    let agrees = differences.is_empty();
    if agrees {
        transcript.push_str("batch agrees\n");
    } else {
        transcript.push_str("batch disagrees\n");
        transcript.push_str(&differences.join(""));
    }
    Ok((transcript, agrees))
}

/// The messages of the server's output.
pub fn frames(mut out: &[u8]) -> Vec<Value> {
    let mut messages = Vec::new();
    while let Some(body) = serve::frame::read(&mut out).expect("the server frames its output") {
        messages.push(serde_json::from_slice(&body).expect("the server writes JSON"));
    }
    messages
}

fn severity(v: &Value) -> &'static str {
    match v.as_u64() {
        Some(1) => "error",
        Some(2) => "warning",
        Some(3) => "note",
        _ => "?",
    }
}

fn range(v: &Value) -> String {
    format!(
        "{}:{}-{}:{}",
        v["start"]["line"], v["start"]["character"], v["end"]["line"], v["end"]["character"]
    )
}

/// One diagnostic line of the transcript.
fn diagnostic_line(d: &Value) -> String {
    format!(
        "{} {} {} {}",
        range(&d["range"]),
        severity(&d["severity"]),
        d["code"].as_str().unwrap_or("?"),
        d["message"].as_str().unwrap_or("?")
    )
}

pub fn render(msg: &Value, out: &mut String, published: &mut BTreeMap<String, Vec<String>>) {
    if msg["method"] == "textDocument/publishDiagnostics" {
        let p = &msg["params"];
        let part = part_of(p["uri"].as_str().unwrap_or("?"));
        out.push_str(&format!("publish {part}"));
        if let Some(v) = p["version"].as_i64() {
            out.push_str(&format!(" v{v}"));
        }
        let list = p["diagnostics"].as_array().cloned().unwrap_or_default();
        if list.is_empty() {
            out.push_str(" none");
        }
        out.push('\n');
        let mut lines = Vec::new();
        for d in &list {
            let line = diagnostic_line(d);
            out.push_str(&format!("  {line}\n"));
            lines.push(line);
            for note in d["relatedInformation"].as_array().into_iter().flatten() {
                let note = format!(
                    "note {} {} {}",
                    part_of(note["location"]["uri"].as_str().unwrap_or("?")),
                    range(&note["location"]["range"]),
                    note["message"].as_str().unwrap_or("?")
                );
                out.push_str(&format!("    {note}\n"));
                lines.push(note);
            }
        }
        published.insert(part, lines);
    } else if msg.get("method").is_none() && msg.get("id").is_some() {
        if let Some(e) = msg.get("error") {
            out.push_str(&format!(
                "error {} {} {}\n",
                msg["id"],
                e["code"],
                e["message"].as_str().unwrap_or("?")
            ));
        } else {
            out.push_str(&format!("reply {} {}\n", msg["id"], msg["result"]));
        }
    } else {
        out.push_str(&format!("message {msg}\n"));
    }
}

/// The diagnostics of a fresh batch `eval` of the client's final texts, by
/// part, as transcript lines.
pub fn batch(opts: &Options, client: &Client) -> BTreeMap<String, Vec<String>> {
    let mut session = api::Session::default();
    session.set_std(opts.config.std);
    let strict = client.init["initializationOptions"]["strict"]
        .as_bool()
        .unwrap_or(opts.config.strict);
    session.set_strict(strict);
    let external: Vec<&str> = opts
        .config
        .external_libraries
        .iter()
        .map(String::as_str)
        .collect();
    session.set_external_libraries(&external);
    let libraries = &client.init["initializationOptions"]["libraries"];
    let related = client.init["capabilities"]["textDocument"]["publishDiagnostics"]["relatedInformation"]
        == true;
    // The files in the order the server holds them: the project's as the
    // command line names them, a file named twice once in each library, then
    // the other open buffers as they joined, named by their URIs.
    let mut files: Vec<(String, String, String)> = opts
        .project
        .iter()
        .map(|(part, lib)| (part.clone(), format!("{ROOT}{part}"), lib.clone()))
        .collect();
    let project: BTreeSet<&str> = opts.project.iter().map(|(p, _)| p.as_str()).collect();
    for part in client
        .joined
        .iter()
        .filter(|p| !project.contains(p.as_str()))
    {
        let library = libraries[uri(part)]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("work")
            .to_owned();
        files.push((part.clone(), uri(part), library));
    }
    for (i, (part, path, library)) in files.iter().enumerate() {
        session.set_file(
            downto::SourceId(i as u32),
            path,
            library,
            client.texts[part].as_str(),
        );
    }
    let report = session.eval(false);
    let at = |span: &downto::Span| {
        let part = &files.get(span.source.0 as usize)?.0;
        let text = &client.texts[part];
        let (sl, sc) = position(text, span.range.start);
        let (el, ec) = position(text, span.range.end);
        Some((part.clone(), format!("{sl}:{sc}-{el}:{ec}")))
    };
    // Each part gets the diagnostics whose range lies in it, those of every
    // library it is named in, in the order `downto eval` prints them: that
    // of the report, sorted by range, code and message.
    let mut diagnostics: Vec<&api::Diagnostic> = report
        .exprs
        .types
        .diagnostics
        .iter()
        .map(|(_, d)| d)
        .collect();
    diagnostics.sort_by(|a, b| {
        (a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    let mut out: BTreeMap<String, Vec<String>> =
        files.iter().map(|f| (f.0.clone(), vec![])).collect();
    for d in diagnostics {
        let Some((part, range)) = at(&d.span) else {
            continue;
        };
        let lines = out.get_mut(&part).unwrap();
        lines.push(format!("{range} {} {} {}", d.severity, d.code, d.message));
        if related {
            for (span, note) in &d.related {
                if let Some((site, range)) = at(span) {
                    lines.push(format!("note {site} {range} {note}"));
                }
            }
        }
    }
    out
}

/// The differences between the diagnostics last published for each file of
/// the project and the batch's.
pub fn agreement(
    opts: &Options,
    client: &Client,
    published: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let mut differences = Vec::new();
    for (part, expected) in batch(opts, client) {
        let got = published.get(&part).cloned().unwrap_or_default();
        if got != expected {
            differences.push(format!("  {part}: published {got:?}, batch {expected:?}\n"));
        }
    }
    differences
}

/// The lit tool: `downto serve SCRIPT [OPTION | [LIB=]PART]...`.
pub fn lit_tool(inv: &craft_lit::Invocation) -> craft_lit::Output {
    let fail = |stderr: String| craft_lit::Output {
        status: 2,
        stdout: String::new(),
        stderr,
    };
    let [action, script, args @ ..] = inv.args.as_slice() else {
        return fail("usage: downto serve SCRIPT [ARG]...".to_owned());
    };
    if action != "serve" {
        return fail(format!("unknown action {action}"));
    }
    let Some(text) = inv.file(script) else {
        return fail(format!("no part {script}"));
    };
    match drive(text, args, &inv.files) {
        Ok((stdout, agrees)) => craft_lit::Output {
            status: if agrees { 0 } else { 1 },
            stdout,
            stderr: String::new(),
        },
        Err(e) => fail(e),
    }
}

/// The parts of a lit fixture as path, library and text: `LIB=PART` on its
/// RUN line names a library, otherwise work.
pub fn fixture_parts(text: &str) -> Vec<(String, String, String)> {
    let mut parts: Vec<(String, String, String)> = Vec::new();
    let mut libraries = BTreeMap::new();
    for line in text.split_inclusive('\n') {
        if let Some(name) = line.trim_end().strip_prefix("-- FILE: ") {
            parts.push((name.to_owned(), String::new(), String::new()));
        } else if let Some(last) = parts.last_mut() {
            last.2.push_str(line);
        } else if let Some(run) = line.trim_end().strip_prefix("-- RUN: ") {
            for arg in run.split_whitespace() {
                if let Some((lib, part)) = arg.split_once('=')
                    && !lib.starts_with('-')
                {
                    libraries.insert(part.to_owned(), lib.to_ascii_lowercase());
                }
            }
        }
    }
    for part in &mut parts {
        part.1 = libraries
            .get(&part.0)
            .cloned()
            .unwrap_or_else(|| "work".to_owned());
    }
    parts
}
