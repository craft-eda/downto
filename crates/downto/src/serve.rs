//! The language server: JSON-RPC over a byte stream, framed by
//! Content-Length headers, driving one [`api::Session`] that the batch
//! actions also use. See docs/decisions/0042-language-server-core.md.
//!
//! A reader thread frames and decodes messages. The session loop handles
//! them one at a time, in arrival order. Before it starts a request, it
//! takes everything that has already arrived, so a request cancelled by a
//! later message in that queue gets a cancellation error. A run of queued
//! changes is analysed once, after its last change. Diagnostics are those of
//! [`api::Session::eval`] for the same files and options, taken file by file
//! from [`api::Session::file_diagnostics`] for the files an edit can affect
//! ([`api::Session::affected`]), and positioned in UTF-16 code units through
//! a [`lines::LineIndex`] built once per document version.
pub mod frame;
pub mod lines;

use crate::SourceId as FileId;
use crate::api::{self, Diagnostic, Severity, StdLibraries};
use lines::LineIndex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::io::{self, BufReader, Read, Write};
use std::sync::Arc;
use std::sync::mpsc;

/// A primary unit and its secondary units: library and primary unit name.
type Group = (crate::base::Name, crate::base::Name);

/// JSON-RPC and protocol error codes.
pub mod code {
    pub const PARSE_ERROR: i32 = -32700;
    pub const INVALID_REQUEST: i32 = -32600;
    pub const METHOD_NOT_FOUND: i32 = -32601;
    pub const INVALID_PARAMS: i32 = -32602;
    pub const SERVER_NOT_INITIALIZED: i32 = -32002;
    pub const REQUEST_CANCELLED: i32 = -32800;
}

/// A file of the project, named on the command line with its library.
#[derive(Debug, Clone)]
pub struct ProjectFile {
    /// The library, as `LIB=` names it, or `work`.
    pub library: String,
    /// The absolute path; diagnostics go to its `file` URI.
    pub path: String,
    /// The text, read when the server starts.
    pub text: String,
}

/// What the server analyses: the options of the batch actions and the files
/// of the project. Open buffers overlay the project files and add files of
/// their own.
#[derive(Debug, Clone)]
pub struct Config {
    pub std: StdLibraries,
    pub strict: bool,
    pub external_libraries: Vec<String>,
    pub files: Vec<ProjectFile>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            std: StdLibraries::Bundled,
            strict: false,
            external_libraries: Vec::new(),
            files: Vec::new(),
        }
    }
}

/// The `file` URI of an absolute path. Bytes other than ASCII letters,
/// digits, `-`, `.`, `_`, `~` and `/` are percent-encoded.
pub fn file_uri(path: &str) -> String {
    let mut uri = String::from("file://");
    if !path.starts_with('/') {
        uri.push('/');
    }
    for &b in path.as_bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
            uri.push(b as char);
        } else {
            uri.push_str(&format!("%{b:02X}"));
        }
    }
    uri
}

/// The path of a `file` URI without an authority, percent-decoded, or
/// `None` for any other URI or an encoding that is not UTF-8.
pub fn uri_path(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return None;
    }
    let mut bytes = Vec::with_capacity(rest.len());
    let mut it = rest.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let hex = [it.next()?, it.next()?];
            let hex = std::str::from_utf8(&hex).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
        } else {
            bytes.push(b);
        }
    }
    let path = String::from_utf8(bytes).ok()?;
    // A drive letter: `/c:/x` names `c:/x`.
    let b = path.as_bytes();
    if b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' {
        return Some(path[1..].to_owned());
    }
    Some(path)
}

/// The key that identifies a document: the path of a `file` URI, resolved
/// through the file system where it exists, or the URI itself.
fn key_of_uri(uri: &str) -> String {
    match uri_path(uri) {
        Some(path) => canonical(&path),
        None => uri.to_owned(),
    }
}

fn canonical(path: &str) -> String {
    std::fs::canonicalize(path)
        .ok()
        .and_then(|p| p.to_str().map(str::to_owned))
        .unwrap_or_else(|| path.to_owned())
}

/// One file of the session: a project file or an open buffer.
struct File {
    /// The URI its diagnostics go to: the client's while it is open.
    uri: String,
    key: String,
    /// The path the session names it by.
    path: String,
    library: String,
    text: Arc<str>,
    lines: LineIndex,
    /// The version of the open buffer.
    version: Option<i32>,
    /// For a project file, its text on disk: the text at start, or of the
    /// buffer when it was last saved.
    saved: Option<Arc<str>>,
}

/// What [`Server::handle`] asks of its caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    /// Stop with this exit status: 0 after `shutdown`, 1 otherwise.
    Exit(i32),
}

/// The work of publishing, counted since the server started.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Work {
    /// Files whose diagnostics were taken from the session.
    pub checked: usize,
    /// Files whose diagnostics were rendered as protocol values.
    pub rendered: usize,
    /// Diagnostics rendered.
    pub diagnostics: usize,
}

/// The state of one language server session.
pub struct Server {
    session: api::Session,
    files: BTreeMap<FileId, File>,
    keys: HashMap<String, FileId>,
    free: Vec<FileId>,
    next: u32,
    /// `initializationOptions.libraries`: libraries of buffers outside the
    /// project by exact URI.
    libraries: Value,
    related: bool,
    incremental: bool,
    initialized: bool,
    shutdown: bool,
    dirty: bool,
    /// The diagnostics last published for each URI.
    published: HashMap<String, Value>,
    analyses: usize,
    /// Files whose text or URI changed since the last publication.
    edited: BTreeSet<FileId>,
    /// Check every file at the next publication: at the first, and after a
    /// file joined or left the project.
    full: bool,
    /// The units and uses of each file at the last publication.
    links: HashMap<FileId, Arc<api::FileLinks>>,
    /// The files holding units of each group, and those using units of it.
    owners: HashMap<Group, BTreeSet<FileId>>,
    users: HashMap<Group, BTreeSet<FileId>>,
    /// The diagnostics each file had when last checked, rendered.
    checked: HashMap<FileId, (Arc<Vec<Diagnostic>>, Value)>,
    /// The open buffers.
    open: BTreeSet<FileId>,
    work: Work,
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn send(out: &mut dyn Write, msg: &Value) -> io::Result<()> {
    frame::write(out, msg.to_string().as_bytes())
}

fn severity(s: Severity) -> u8 {
    match s {
        Severity::Error => 1,
        Severity::Warning => 2,
        Severity::Note => 3,
    }
}

fn index(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|n| usize::try_from(n).ok())
}

/// The line and character of a protocol position.
fn position(v: &Value) -> Option<(usize, usize)> {
    Some((index(&v["line"])?, index(&v["character"])?))
}

impl Server {
    pub fn new(config: Config) -> Self {
        let mut session = api::Session::default();
        session.set_std(config.std);
        session.set_strict(config.strict);
        let external: Vec<&str> = config
            .external_libraries
            .iter()
            .map(String::as_str)
            .collect();
        session.set_external_libraries(&external);
        let mut server = Self {
            session,
            files: BTreeMap::new(),
            keys: HashMap::new(),
            free: Vec::new(),
            next: 0,
            libraries: Value::Null,
            related: false,
            incremental: false,
            initialized: false,
            shutdown: false,
            dirty: false,
            published: HashMap::new(),
            analyses: 0,
            edited: BTreeSet::new(),
            full: true,
            links: HashMap::new(),
            owners: HashMap::new(),
            users: HashMap::new(),
            checked: HashMap::new(),
            open: BTreeSet::new(),
            work: Work::default(),
        };
        for f in config.files {
            let Some(id) = server.fresh_id() else {
                break;
            };
            let text: Arc<str> = f.text.into();
            let key = canonical(&f.path);
            server
                .session
                .set_file_stable(id, &f.path, &f.library, text.clone());
            // A file named in two libraries: a buffer overlays the first.
            server.keys.entry(key.clone()).or_insert(id);
            server.files.insert(
                id,
                File {
                    uri: file_uri(&f.path),
                    key,
                    path: f.path,
                    library: f.library,
                    lines: LineIndex::new(&text),
                    text: text.clone(),
                    version: None,
                    saved: Some(text),
                },
            );
        }
        server
    }

    /// The session, for tests that count the work an edit causes.
    pub fn session(&self) -> &api::Session {
        &self.session
    }

    /// How many times the server has analysed the project to publish.
    pub fn analyses(&self) -> usize {
        self.analyses
    }

    /// The work of publishing so far.
    pub fn work(&self) -> Work {
        self.work
    }

    /// Whether an accepted change awaits analysis.
    pub fn dirty(&self) -> bool {
        self.dirty
    }

    /// An id for a new file, below the ids of the bundled files, or `None`
    /// when every such id is taken.
    fn fresh_id(&mut self) -> Option<FileId> {
        if let Some(id) = self.free.pop() {
            return Some(id);
        }
        let id = FileId(self.next);
        if id >= api::FIRST_BUNDLED_FILE {
            return None;
        }
        self.next += 1;
        Some(id)
    }

    /// Answer a request that a later message cancelled before it started.
    /// Returns false when the request is not one the server would run.
    pub fn cancel(&mut self, id: &Value, out: &mut dyn Write) -> io::Result<bool> {
        if !self.initialized || self.shutdown {
            return Ok(false);
        }
        send(
            out,
            &error(id, code::REQUEST_CANCELLED, "Request cancelled"),
        )?;
        Ok(true)
    }

    /// Handle one decoded message, or `Err` for a body that is not JSON.
    pub fn handle(&mut self, msg: Result<Value, ()>, out: &mut dyn Write) -> io::Result<Flow> {
        let Ok(msg) = msg else {
            send(out, &error(&Value::Null, code::PARSE_ERROR, "Parse error"))?;
            return Ok(Flow::Continue);
        };
        let id = &msg["id"];
        let p = &msg["params"];
        let has_id = msg.get("id").is_some();
        let valid_id = id.is_string() || id.as_i64().is_some_and(|n| i32::try_from(n).is_ok());
        let Some(method) = msg["method"]
            .as_str()
            .filter(|_| msg["jsonrpc"] == "2.0" && (!has_id || valid_id))
        else {
            // A response to a request of the server never gets a reply.
            if msg.get("method").is_some()
                || (msg.get("result").is_none() && msg.get("error").is_none())
            {
                let reply_id = if valid_id { id } else { &Value::Null };
                send(
                    out,
                    &error(reply_id, code::INVALID_REQUEST, "Invalid request"),
                )?;
            }
            return Ok(Flow::Continue);
        };
        if !has_id {
            if method == "exit" {
                return Ok(Flow::Exit(if self.shutdown { 0 } else { 1 }));
            }
            if self.initialized && !self.shutdown {
                self.notification(method, p, out)?;
            }
            return Ok(Flow::Continue);
        }
        let reply = match method {
            "initialize" if !self.initialized => {
                self.initialized = true;
                json!({"jsonrpc":"2.0","id":id,"result":self.initialize(p)})
            }
            _ if !self.initialized => {
                error(id, code::SERVER_NOT_INITIALIZED, "Server not initialized")
            }
            _ if self.shutdown || method == "initialize" => {
                error(id, code::INVALID_REQUEST, "Invalid request")
            }
            "shutdown" => {
                self.shutdown = true;
                json!({"jsonrpc":"2.0","id":id,"result":null})
            }
            "textDocument/definition" => match self.definition(p) {
                Some(location) => json!({"jsonrpc":"2.0","id":id,"result":location}),
                None => error(id, code::INVALID_PARAMS, "Invalid params"),
            },
            _ => error(id, code::METHOD_NOT_FOUND, "Method not found"),
        };
        send(out, &reply)?;
        Ok(Flow::Continue)
    }

    fn initialize(&mut self, p: &Value) -> Value {
        let options = &p["initializationOptions"];
        self.related =
            p["capabilities"]["textDocument"]["publishDiagnostics"]["relatedInformation"] == true;
        self.libraries = options["libraries"].clone();
        if let Some(strict) = options["strict"].as_bool() {
            self.session.set_strict(strict);
        }
        self.incremental = options["sync"] == "incremental";
        let sync = if self.incremental { 2 } else { 1 };
        json!({"capabilities":{
            "textDocumentSync":sync,
            "positionEncoding":"utf-16",
            "definitionProvider":true
        }})
    }

    fn notification(&mut self, method: &str, p: &Value, out: &mut dyn Write) -> io::Result<()> {
        match method {
            "initialized" => {
                // The project files' own diagnostics.
                self.dirty |= !self.files.is_empty();
            }
            "textDocument/didOpen" => {
                self.open(p);
            }
            "textDocument/didChange" => {
                self.change(p);
            }
            "textDocument/didSave" => {
                self.save(p);
            }
            "textDocument/didClose" => {
                self.close(p, out)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn library_of_uri(&self, uri: &str) -> String {
        self.libraries[uri]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("work")
            .to_owned()
    }

    fn open(&mut self, p: &Value) -> Option<()> {
        let doc = &p["textDocument"];
        let uri = doc["uri"].as_str()?;
        let version = i32::try_from(doc["version"].as_i64()?).ok()?;
        let text: Arc<str> = doc["text"].as_str()?.into();
        let key = key_of_uri(uri);
        let id = match self.keys.get(&key) {
            Some(&id) if self.files[&id].version.is_some() => return None,
            Some(&id) => id,
            None => {
                let id = self.fresh_id()?;
                self.keys.insert(key.clone(), id);
                self.files.insert(
                    id,
                    File {
                        uri: uri.to_owned(),
                        key,
                        path: uri.to_owned(),
                        library: self.library_of_uri(uri),
                        lines: LineIndex::new(""),
                        text: "".into(),
                        version: None,
                        saved: None,
                    },
                );
                // A file joins the project.
                self.full = true;
                id
            }
        };
        let file = self.files.get_mut(&id)?;
        file.uri = uri.to_owned();
        file.version = Some(version);
        self.open.insert(id);
        self.published.remove(uri);
        self.set_text(id, text);
        Some(())
    }

    fn set_text(&mut self, id: FileId, text: Arc<str>) {
        let Some(file) = self.files.get_mut(&id) else {
            return;
        };
        if *file.text != *text {
            file.lines = LineIndex::new(&text);
            file.text = text;
        }
        // Its URI may have changed too, which related information names.
        self.edited.insert(id);
        self.session
            .set_file(id, &file.path, &file.library, file.text.clone());
        self.dirty = true;
    }

    fn open_file(&self, p: &Value) -> Option<FileId> {
        let uri = p["textDocument"]["uri"].as_str()?;
        let &id = self.keys.get(&key_of_uri(uri))?;
        self.files[&id].version.is_some().then_some(id)
    }

    /// Apply the changes of one notification in order, each to the text the
    /// previous one left. A notification with an older or equal version, or
    /// with any malformed change, changes nothing.
    fn change(&mut self, p: &Value) -> Option<()> {
        let id = self.open_file(p)?;
        let version = i32::try_from(p["textDocument"]["version"].as_i64()?).ok()?;
        let file = &self.files[&id];
        if version <= file.version? {
            return None;
        }
        let changes = p["contentChanges"].as_array()?;
        // The text after the changes so far, when one changed it, and its
        // index once a ranged change needs it.
        let mut text: Option<String> = None;
        let mut lines: Option<LineIndex> = None;
        for c in changes {
            let new = c["text"].as_str()?;
            let Some(range) = c.get("range") else {
                text = Some(new.to_owned());
                lines = None;
                continue;
            };
            let (current, index) = match &text {
                None => (&*file.text, &file.lines),
                Some(t) => (t.as_str(), &*lines.get_or_insert_with(|| LineIndex::new(t))),
            };
            let (sl, sc) = position(&range["start"])?;
            let (el, ec) = position(&range["end"])?;
            if (el, ec) < (sl, sc) {
                return None;
            }
            let start = index.offset(current, sl, sc);
            let end = index.offset(current, el, ec).max(start);
            let mut edited = String::with_capacity(current.len() - (end - start) + new.len());
            edited.push_str(&current[..start]);
            edited.push_str(new);
            edited.push_str(&current[end..]);
            text = Some(edited);
            lines = None;
        }
        self.files.get_mut(&id)?.version = Some(version);
        if let Some(text) = text {
            self.set_text(id, text.into());
        }
        Some(())
    }

    fn save(&mut self, p: &Value) -> Option<()> {
        let id = self.open_file(p)?;
        let file = self.files.get_mut(&id)?;
        if file.saved.is_some() {
            file.saved = Some(match p["text"].as_str() {
                Some(text) => text.into(),
                None => file.text.clone(),
            });
        }
        Some(())
    }

    /// Close a buffer. A project file returns to its text on disk and keeps
    /// its diagnostics; any other file leaves the project and its
    /// diagnostics are cleared.
    fn close(&mut self, p: &Value, out: &mut dyn Write) -> io::Result<()> {
        let Some(id) = self.open_file(p) else {
            return Ok(());
        };
        let clear = |uri: &str| json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}});
        let Some(file) = self.files.get_mut(&id) else {
            return Ok(());
        };
        let uri = std::mem::take(&mut file.uri);
        file.version = None;
        self.open.remove(&id);
        match file.saved.clone() {
            Some(saved) => {
                file.uri = file_uri(&file.path);
                let disk_uri = file.uri.clone();
                self.published.remove(&uri);
                if disk_uri != uri {
                    send(out, &clear(&uri))?;
                }
                // Published again, whatever was published before.
                self.published.insert(disk_uri, Value::Null);
                self.set_text(id, saved);
            }
            None => {
                let key = std::mem::take(&mut file.key);
                self.files.remove(&id);
                self.keys.remove(&key);
                self.published.remove(&uri);
                self.session.remove_file(id);
                self.free.push(id);
                self.dirty = true;
                self.checked.remove(&id);
                self.full = true;
                send(out, &clear(&uri))?;
            }
        }
        Ok(())
    }

    fn range(&self, file: &File, range: &std::ops::Range<usize>) -> Value {
        let (sl, sc) = file.lines.position(range.start);
        let (el, ec) = file.lines.position(range.end);
        json!({"start":{"line":sl,"character":sc},"end":{"line":el,"character":ec}})
    }

    fn diagnostic(&self, file: &File, d: &Diagnostic) -> Value {
        let mut v = json!({
            "range": self.range(file, &d.span.range),
            "severity": severity(d.severity),
            "source": "downto",
            "code": d.code,
            "message": d.message,
        });
        if self.related {
            // Sites in the bundled libraries have no URI.
            let notes: Vec<Value> = d
                .related
                .iter()
                .filter_map(|(span, note)| {
                    let f = self.files.get(&span.source)?;
                    Some(json!({"location":{"uri":f.uri,"range":self.range(f, &span.range)},"message":note}))
                })
                .collect();
            if !notes.is_empty() {
                v["relatedInformation"] = Value::Array(notes);
            }
        }
        v
    }

    /// Record the units and uses of a file.
    fn link(&mut self, id: FileId) {
        let Some(links) = self.session.file_links(id) else {
            return;
        };
        for g in &links.groups {
            self.owners.entry(g.clone()).or_default().insert(id);
        }
        for g in &links.uses {
            self.users.entry(g.clone()).or_default().insert(id);
        }
        self.links.insert(id, links);
    }

    /// Forget the units and uses of a file, returning its groups.
    fn unlink(&mut self, id: FileId) -> Vec<Group> {
        let Some(links) = self.links.remove(&id) else {
            return Vec::new();
        };
        for g in &links.groups {
            if let Some(set) = self.owners.get_mut(g) {
                set.remove(&id);
            }
        }
        for g in &links.uses {
            if let Some(set) = self.users.get_mut(g) {
                set.remove(&id);
            }
        }
        links.groups.clone()
    }

    /// The files whose diagnostics an edit of `edited` can change, those
    /// included, after recording their new units and uses: every file that
    /// holds a unit of an edited file's groups or uses one, and so on
    /// through the groups of those files. `None` when an edited file's units
    /// changed, which can change any file's diagnostics.
    fn affected(&mut self, edited: &[FileId]) -> Option<BTreeSet<FileId>> {
        for &id in edited {
            let new = self.session.file_links(id)?;
            if self.links.get(&id).is_none_or(|old| old.units != new.units) {
                return None;
            }
        }
        let mut files: BTreeSet<FileId> = edited.iter().copied().collect();
        let mut queue: Vec<Group> = Vec::new();
        for &id in edited {
            queue.extend(self.unlink(id));
            self.link(id);
            queue.extend(self.links[&id].groups.iter().cloned());
        }
        let mut seen: std::collections::HashSet<Group> = queue.iter().cloned().collect();
        while let Some(g) = queue.pop() {
            let holders = self.owners.get(&g).into_iter().flatten();
            for &f in holders.chain(self.users.get(&g).into_iter().flatten()) {
                if files.insert(f) {
                    for h in self.links.get(&f).into_iter().flat_map(|l| l.groups.iter()) {
                        if seen.insert(h.clone()) {
                            queue.push(h.clone());
                        }
                    }
                }
            }
        }
        Some(files)
    }

    /// Analyse what a change awaiting analysis can affect and publish
    /// diagnostics: for every open buffer, and for every other project file
    /// whose diagnostics differ from those last published for it.
    ///
    /// The files checked are the open buffers and those [`Server::affected`]
    /// names for the files edited since the last publication, or every file
    /// at the first publication, after a file joined or left the project,
    /// and when the units of an edited file changed. A checked file is
    /// rendered again when its diagnostics changed or it is affected, since
    /// related information names positions in the files it depends on.
    pub fn publish(&mut self, out: &mut dyn Write) -> io::Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.dirty = false;
        self.analyses += 1;
        let edited: Vec<FileId> = std::mem::take(&mut self.edited)
            .into_iter()
            .filter(|id| self.files.contains_key(id))
            .collect();
        let affected = match std::mem::take(&mut self.full) {
            false => self.affected(&edited),
            true => None,
        };
        let (check, affected): (Vec<FileId>, BTreeSet<FileId>) = match affected {
            Some(affected) => (
                affected
                    .iter()
                    .chain(&self.open)
                    .copied()
                    .filter(|id| self.files.contains_key(id))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect(),
                affected,
            ),
            None => {
                self.links.clear();
                self.owners.clear();
                self.users.clear();
                let all: Vec<FileId> = self.files.keys().copied().collect();
                for &id in &all {
                    self.link(id);
                }
                // Every file is rendered again: one that left the project or
                // changed its URI may be named by any.
                let rendered = all.iter().copied().collect();
                (all, rendered)
            }
        };
        for &id in &check {
            let diagnostics = self.session.file_diagnostics(id);
            self.work.checked += 1;
            let same = self
                .checked
                .get(&id)
                .is_some_and(|(old, _)| Arc::ptr_eq(old, &diagnostics) || **old == *diagnostics);
            if same && !affected.contains(&id) {
                continue;
            }
            let file = &self.files[&id];
            let rendered: Vec<Value> = diagnostics
                .iter()
                .map(|d| self.diagnostic(file, d))
                .collect();
            self.work.rendered += 1;
            self.work.diagnostics += rendered.len();
            self.checked
                .insert(id, (diagnostics, Value::Array(rendered)));
        }
        let mut order: Vec<(&str, FileId)> = check
            .iter()
            .map(|id| (self.files[id].uri.as_str(), *id))
            .collect();
        order.sort();
        let mut sent = Vec::new();
        for (uri, id) in order {
            let file = &self.files[&id];
            let diagnostics = self.checked[&id].1.clone();
            let mut params = json!({"uri":uri,"diagnostics":diagnostics});
            match file.version {
                Some(version) => params["version"] = json!(version),
                None => {
                    let empty = Value::Array(Vec::new());
                    if *self.published.get(uri).unwrap_or(&empty) == params["diagnostics"] {
                        continue;
                    }
                }
            }
            send(
                out,
                &json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":params}),
            )?;
            sent.push((uri.to_owned(), params["diagnostics"].take()));
        }
        self.published.extend(sent);
        Ok(())
    }

    fn definition(&self, p: &Value) -> Option<Value> {
        let uri = p["textDocument"]["uri"].as_str()?;
        let (line, character) = position(&p["position"])?;
        let Some(file) = self
            .keys
            .get(&key_of_uri(uri))
            .and_then(|id| self.files.get(id))
            .filter(|f| f.version.is_some())
        else {
            return Some(Value::Null);
        };
        let id = self.keys[&file.key];
        let target = file
            .lines
            .exact_offset(&file.text, line, character)
            .and_then(|byte| self.session.declaration_at(id, byte));
        // A declaration in a bundled library has no URI.
        let found = target.and_then(|span| {
            let f = self.files.get(&span.source)?;
            Some(json!({"uri":f.uri,"range":self.range(f, &span.range)}))
        });
        Some(found.unwrap_or(Value::Null))
    }
}

/// What the reader thread passes on.
enum Incoming {
    Message(Result<Value, ()>),
    /// The end of the input: clean between messages, or a framing error.
    End(io::Result<()>),
}

fn is_change(item: Option<&Incoming>) -> bool {
    matches!(item, Some(Incoming::Message(Ok(m))) if m["method"] == "textDocument/didChange")
}

fn cancelled(queue: &VecDeque<Incoming>, id: &Value) -> bool {
    queue.iter().any(|item| {
        matches!(item, Incoming::Message(Ok(m))
            if m["method"] == "$/cancelRequest" && m.get("id").is_none() && m["params"]["id"] == *id)
    })
}

fn incoming(read: io::Result<Option<Vec<u8>>>) -> Incoming {
    match read {
        Ok(Some(body)) => Incoming::Message(serde_json::from_slice(&body).map_err(|_| ())),
        Ok(None) => Incoming::End(Ok(())),
        Err(e) => Incoming::End(Err(e)),
    }
}

/// Serve one client until `exit`, the end of the input or a framing error.
/// Returns the exit status: 0 for `exit` after `shutdown`, 1 otherwise. A
/// framing error is `Err` and ends the session, as the stream cannot be
/// resynchronised.
pub fn run(
    config: Config,
    input: impl Read + Send + 'static,
    mut out: impl Write,
) -> io::Result<i32> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut input = BufReader::new(input);
        loop {
            let item = incoming(frame::read(&mut input));
            let end = matches!(item, Incoming::End(_));
            if tx.send(item).is_err() || end {
                return;
            }
        }
    });
    serve(
        &mut Server::new(config),
        VecDeque::new(),
        Some(&rx),
        &mut out,
    )
}

/// Serve the messages of `input` as if all of them had arrived before the
/// first was handled: [`run`] at its most coalescing, and deterministic, for
/// tests.
pub fn run_queued(server: &mut Server, input: &[u8], out: &mut dyn Write) -> io::Result<i32> {
    let mut queue = VecDeque::new();
    let mut input = input;
    loop {
        let item = incoming(frame::read(&mut input));
        let end = matches!(item, Incoming::End(_));
        queue.push_back(item);
        if end {
            break;
        }
    }
    serve(server, queue, None, out)
}

/// The session loop over the messages queued and those still to come from
/// `source`.
fn serve(
    server: &mut Server,
    mut queue: VecDeque<Incoming>,
    source: Option<&mpsc::Receiver<Incoming>>,
    out: &mut dyn Write,
) -> io::Result<i32> {
    let drain = |queue: &mut VecDeque<Incoming>| {
        if let Some(rx) = source {
            queue.extend(rx.try_iter());
        }
    };
    loop {
        if queue.is_empty()
            && let Some(item) = source.and_then(|rx| rx.recv().ok())
        {
            queue.push_back(item);
        }
        drain(&mut queue);
        let Some(item) = queue.pop_front() else {
            // The reader stopped without a word: the input is gone.
            return Ok(1);
        };
        match item {
            Incoming::End(end) => return end.map(|()| 1),
            Incoming::Message(msg) => {
                let cancel = match &msg {
                    Ok(m)
                        if m["method"].is_string()
                            && m.get("id").is_some()
                            && cancelled(&queue, &m["id"]) =>
                    {
                        server.cancel(&m["id"], out)?
                    }
                    _ => false,
                };
                if !cancel && let Flow::Exit(status) = server.handle(msg, out)? {
                    return Ok(status);
                }
            }
        }
        if server.dirty() {
            drain(&mut queue);
            if !is_change(queue.front()) {
                server.publish(out)?;
            }
        }
    }
}
