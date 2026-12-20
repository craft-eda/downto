//! Synchronous stdio adapter. URIs are opaque keys supplied by the client.
use downto::{Session, SourceId, Span, binding::Bindings};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, BufRead, Read, Write},
    process::ExitCode,
};

fn frame(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut headers = input.by_ref().take(8192);
    let mut length = None;
    loop {
        let mut line = String::new();
        if headers.read_line(&mut line)? == 0 {
            if headers.limit() == 8192 {
                return Ok(None);
            }
            return Err(io::ErrorKind::InvalidData.into());
        }
        if line == "\r\n" {
            break;
        }
        let line = line
            .strip_suffix("\r\n")
            .ok_or(io::ErrorKind::InvalidData)?;
        if !line.is_ascii() || line.contains('\r') {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let (key, value) = line.split_once(':').ok_or(io::ErrorKind::InvalidData)?;
        if key.eq_ignore_ascii_case("Content-Length") {
            let value = value.trim_matches([' ', '\t']);
            if length.is_some() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            length = value
                .parse::<usize>()
                .ok()
                .filter(|&n| n <= 16 * 1024 * 1024);
            if length.is_none() {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
    }
    let mut bytes = vec![0; length.ok_or(io::ErrorKind::InvalidData)?];
    input.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}

fn send(out: &mut impl Write, mut msg: Value) -> io::Result<()> {
    msg["jsonrpc"] = json!("2.0");
    let s = msg.to_string();
    write!(out, "Content-Length: {}\r\n\r\n{s}", s.len())?;
    out.flush()
}
fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"id":id,"error":{"code":code,"message":message}})
}

struct Document {
    id: SourceId,
    version: i32,
    starts: Vec<usize>,
    // Byte offsets after multibyte characters and cumulative UTF-8 excess over UTF-16.
    excess: Vec<(usize, usize)>,
}
impl Document {
    fn new(id: SourceId, version: i32, text: &str) -> Self {
        let mut starts = vec![0];
        let mut excess = vec![(0, 0)];
        let mut delta = 0;
        for (i, c) in text.char_indices().filter(|(_, c)| !c.is_ascii()) {
            delta += c.len_utf8() - c.len_utf16();
            excess.push((i + c.len_utf8(), delta));
        }
        for (i, c) in text.bytes().enumerate() {
            if c == b'\n' || (c == b'\r' && text.as_bytes().get(i + 1) != Some(&b'\n')) {
                starts.push(i + 1)
            }
        }
        Self {
            id,
            version,
            starts,
            excess,
        }
    }
    fn position(&self, byte: usize) -> Value {
        let line = self.starts.partition_point(|&i| i <= byte) - 1;
        let units = |pos| pos - self.excess[self.excess.partition_point(|&(i, _)| i <= pos) - 1].1;
        let character = units(byte) - units(self.starts[line]);
        json!({"line":line,"character":character})
    }
    fn range(&self, span: &Span) -> Value {
        json!({"start":self.position(span.range.start),"end":self.position(span.range.end)})
    }
    fn offset(&self, text: &str, line: usize, mut column: usize) -> Option<usize> {
        let start = *self.starts.get(line)?;
        let s = text[start..].split(['\r', '\n']).next()?;
        for (i, c) in s.char_indices() {
            if column == 0 {
                return Some(start + i);
            }
            column = column.checked_sub(c.len_utf16())?;
        }
        Some(start + s.len())
    }
}

#[derive(Default)]
struct Server {
    session: Session,
    /// Name resolution, for navigation.
    resolver: downto::api::Session,
    bindings: Bindings,
    docs: BTreeMap<String, Document>,
    libraries: Value,
    related: bool,
    next: u32,
    free: Vec<SourceId>,
}
impl Server {
    fn update(&mut self, method: &str, p: &Value) -> Option<()> {
        let doc = &p["textDocument"];
        let uri = doc["uri"].as_str()?;
        let version = doc["version"].as_i64()?.try_into().ok()?;
        let (id, text) = if method == "textDocument/didOpen" {
            let text = doc["text"].as_str()?;
            if self.docs.contains_key(uri) {
                return None;
            }
            let id = if let Some(id) = self.free.pop() {
                id
            } else {
                self.next = self.next.checked_add(1)?;
                SourceId(self.next)
            };
            (id, text)
        } else {
            let old = self.docs.get(uri)?;
            let changes = p["contentChanges"].as_array()?;
            if version <= old.version
                || changes
                    .iter()
                    .any(|c| c.get("range").is_some() || !c["text"].is_string())
            {
                return None;
            }
            (old.id, changes.last()?["text"].as_str()?)
        };
        self.session.set_source(id, text);
        let library = self.library(uri).to_owned();
        self.resolver.set_file(id, uri, &library, text);
        self.docs
            .insert(uri.into(), Document::new(id, version, text));
        Some(())
    }
    fn library(&self, uri: &str) -> &str {
        self.libraries[uri]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("work")
    }
    fn refresh(&mut self, out: &mut impl Write) -> io::Result<()> {
        let sources: Vec<_> = self
            .docs
            .iter()
            .map(|(uri, d)| (d.id, self.library(uri)))
            .collect();
        self.bindings = self
            .session
            .bind(&sources)
            .map_err(|_| io::ErrorKind::InvalidInput)?;
        for (uri, d) in &self.docs {
            let errors = &self.bindings.diagnostics;
            let first = errors.partition_point(|e| e.span.source.0 < d.id.0);
            let diagnostics: Vec<_> = errors[first..]
                .iter()
                .take_while(|e| e.span.source == d.id)
                .map(|e| {
                    let mut diagnostic=json!({
                        "range": d.range(&e.span),
                        "severity": 1,
                        "source": "downto",
                        "code": e.code,
                        "message": e.message
                    });
                    if self.related {
                        let notes:Vec<_>=self.bindings.related_types(e).into_iter().filter_map(|(message,span)|{
                            let (uri,doc)=self.docs.iter().find(|(_,doc)|doc.id==span.source)?;
                            Some(json!({"message":message,"location":{"uri":uri,"range":doc.range(span)}}))
                        }).collect();
                        if !notes.is_empty(){diagnostic["relatedInformation"]=Value::Array(notes)}
                    }
                    diagnostic
                })
                .collect();
            send(
                out,
                json!({"method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":d.version,"diagnostics":diagnostics}}),
            )?;
        }
        Ok(())
    }
    fn definition(&self, p: &Value) -> Option<Value> {
        let uri = p["textDocument"]["uri"].as_str()?;
        let coord = |key: &str| usize::try_from(p["position"][key].as_u64()?).ok();
        let (line, col) = (coord("line")?, coord("character")?);
        let Some(d) = self.docs.get(uri) else {
            return Some(Value::Null);
        };
        let target = d
            .offset(self.bindings.text(d.id)?, line, col)
            .and_then(|byte| self.resolver.declaration_at(d.id, byte));
        // A declaration in a bundled library has no document of the client.
        let found = target.and_then(|span| {
            let (uri, doc) = self.docs.iter().find(|(_, d)| d.id == span.source)?;
            Some(json!({"uri":uri,"range":doc.range(&span)}))
        });
        Some(found.unwrap_or(Value::Null))
    }
}

pub fn run() -> io::Result<ExitCode> {
    let (mut input, mut out) = (io::stdin().lock(), io::stdout().lock());
    let mut server = Server::default();
    let mut initialized = false;
    let mut shutdown = false;
    while let Some(bytes) = frame(&mut input)? {
        let Ok(msg) = serde_json::from_slice::<Value>(&bytes) else {
            send(&mut out, error(&Value::Null, -32700, "Parse error"))?;
            continue;
        };
        let id = &msg["id"];
        let p = &msg["params"];
        let valid_id = id.is_string() || id.as_i64().is_some_and(|n| i32::try_from(n).is_ok());
        let Some(method) = msg["method"]
            .as_str()
            .filter(|_| msg["jsonrpc"] == "2.0" && (msg.get("id").is_none() || valid_id))
        else {
            // A response to a request must never trigger another response.
            if msg.get("method").is_some()
                || (msg.get("result").is_none() && msg.get("error").is_none())
            {
                let reply_id = if valid_id { id } else { &Value::Null };
                send(&mut out, error(reply_id, -32600, "Invalid request"))?;
            }
            continue;
        };
        if msg.get("id").is_none() {
            match method {
                "exit" => {
                    return Ok(if shutdown {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::FAILURE
                    });
                }
                _ if !initialized || shutdown => {}
                "textDocument/didOpen" | "textDocument/didChange" => {
                    if server.update(method, p).is_some() {
                        server.refresh(&mut out)?
                    }
                }
                "textDocument/didClose" => {
                    if let Some(uri) = p["textDocument"]["uri"].as_str()
                        && let Some(doc) = server.docs.remove(uri)
                    {
                        server.session.set_source(doc.id, "");
                        server.resolver.remove_file(doc.id);
                        server.free.push(doc.id);
                        send(
                            &mut out,
                            json!({"method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}}),
                        )?;
                        server.refresh(&mut out)?;
                    }
                }
                _ => {}
            }
            continue;
        }
        let reply = match method {
            "initialize" if !initialized => {
                server.related = p["capabilities"]["textDocument"]["publishDiagnostics"]["relatedInformation"]
                    == true;
                server.libraries = p["initializationOptions"]["libraries"].clone();
                initialized = true;
                json!({"id":id,"result":{"capabilities":{"textDocumentSync":1,"positionEncoding":"utf-16","definitionProvider":true}}})
            }
            _ if !initialized => error(id, -32002, "Server not initialized"),
            _ if shutdown || method == "initialize" => error(id, -32600, "Invalid request"),
            "shutdown" => {
                shutdown = true;
                json!({"id":id,"result":null})
            }
            "textDocument/definition" => match server.definition(p) {
                Some(location) => json!({"id":id,"result":location}),
                None => error(id, -32602, "Invalid params"),
            },
            _ => error(id, -32601, "Method not found"),
        };
        send(&mut out, reply)?;
    }
    Ok(ExitCode::FAILURE)
}

#[test]
fn reject_malformed_framing() {
    for data in [
        "Content-Length: +2\r\n\r\n{}",
        "Content-Length: 2\n\r\n{}",
        "Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
        "Content-Length: 16777217\r\n\r\n",
    ] {
        assert_eq!(
            frame(&mut data.as_bytes()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
