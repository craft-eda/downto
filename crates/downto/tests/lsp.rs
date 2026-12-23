use serde_json::{Value, json};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn exchange(messages: Vec<Value>) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_downto"))
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for mut msg in messages {
        if msg.get("jsonrpc").is_none() {
            msg["jsonrpc"] = json!("2.0");
        }
        let s = msg.to_string();
        write!(input, "Content-Length: {}\r\n\r\n{s}", s.len()).unwrap();
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let mut data = std::str::from_utf8(&out.stdout).unwrap();
    let mut replies = vec![];
    while !data.is_empty() {
        let (header, rest) = data.split_once("\r\n\r\n").unwrap();
        let len = header
            .strip_prefix("Content-Length: ")
            .unwrap()
            .parse()
            .unwrap();
        let (msg, rest) = rest.split_at(len);
        let reply: Value = serde_json::from_str(msg).unwrap();
        assert_eq!(reply["jsonrpc"], "2.0");
        replies.push(reply);
        data = rest;
    }
    replies
}
fn open(uri: &str, text: &str) -> Value {
    json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"languageId":"vhdl","version":1,"text":text}}})
}
fn definition(uri: &str, line: u32, character: u32) -> Value {
    json!({"id":"jump","method":"textDocument/definition","params":{"textDocument":{"uri":uri},"position":{"line":line,"character":character}}})
}
fn finish(mut requests: Vec<Value>) -> Vec<Value> {
    requests.extend([
        json!({"id":9,"method":"shutdown"}),
        json!({"method":"exit"}),
    ]);
    let mut replies = exchange(requests);
    assert_eq!(
        replies.pop().unwrap(),
        json!({"jsonrpc":"2.0","id":9,"result":null})
    );
    replies
}
#[test]
fn cross_library_edits_refresh_navigation() {
    let a = "file:///a.vhd";
    let b = "file:///b.vhd";
    let change = |version, text: &str| json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":b,"version":version},"contentChanges":[{"text":text}]}});
    let msgs = finish(vec![
        json!({"id":0,"method":"initialize","params":{"initializationOptions":{"libraries":{(b):"util"}}}}),
        json!({"method":"initialized","params":{}}),
        open(
            a,
            "library util;\r\n/*💡*/ use util.words.all; entity cpu is end;",
        ),
        open(b, "/*💡*/ package Words is end;"),
        definition(a, 1, 16),
        change(2, "package Other is end;"),
        change(1, "package Words is end;"),
        definition(a, 1, 16),
        json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":b}}}),
    ]);
    // Incremental sync is advertised (TextDocumentSyncOptions, change 2);
    // this client still sends whole documents, which are applied.
    assert_eq!(
        msgs[0]["result"]["capabilities"]["textDocumentSync"],
        json!({"openClose":true,"change":2,"save":{"includeText":false}})
    );
    assert_eq!(msgs[1]["params"]["diagnostics"][0]["code"], "DT0202");
    assert_eq!(msgs[2]["params"]["uri"], a);
    assert_eq!(msgs[2]["params"]["diagnostics"], json!([]));
    assert_eq!(
        msgs[4]["result"],
        json!({"uri":b,"range":{"start":{"line":0,"character":15},"end":{"line":0,"character":20}}})
    );
    assert_eq!(msgs[5]["params"]["diagnostics"][0]["code"], "DT0202");
    assert_eq!(msgs[7]["id"], "jump");
    assert!(msgs[7]["result"].is_null());
    assert_eq!(msgs[8]["params"], json!({"uri":b,"diagnostics":[]}));
    assert_eq!(msgs.len(), 10);
}
#[test]
fn server_rejects_invalid_requests() {
    let replies = finish(vec![
        definition("file:///x", 0, 0),
        json!({"id":1,"method":"initialize","params":{}}),
        json!({"id":2,"method":"unsupported"}),
        json!({"id":3,"method":"textDocument/definition","params":{}}),
    ]);
    assert_eq!(replies[0]["error"]["code"], -32002);
    assert_eq!(replies[2]["error"]["code"], -32601);
    assert_eq!(replies[3]["error"]["code"], -32602);
}

#[test]
fn imported_constant_tracks_reopened_buffer() {
    let a = "untitled:consumer";
    let b = "untitled:defs";
    let user = "use work.defs.all;\rpackage Consumer is constant N:integer:=WIDTH; end;";
    let msgs = finish(vec![
        json!({"id":0,"method":"initialize","params":{}}),
        open(a, user),
        open(b, "package defs is constant Width:integer:=42; end;"),
        definition(a, 1, 41),
        json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":b}}}),
        open(b, "package defs is end;"),
        definition(a, 1, 41),
    ]);
    assert_eq!(msgs[4]["result"]["uri"], b);
    assert_eq!(msgs[4]["result"]["range"]["start"]["character"], 25);
    assert_eq!(msgs[7]["params"]["diagnostics"][0]["code"], "DT0206");
    assert_eq!(msgs[9]["result"], Value::Null);
}

#[test]
fn invalid_envelopes_leave_server_uninitialized() {
    let replies = finish(vec![
        json!({"jsonrpc":"1.0","id":1,"method":"initialize"}),
        json!({"id":3,"method":7}),
        json!({"id":4,"method":"initialize","params":{}}),
    ]);
    assert_eq!(replies[0]["error"]["code"], -32600);
    assert_eq!(replies[1]["error"]["code"], -32600);
    assert_eq!(
        replies[2]["result"]["capabilities"]["definitionProvider"],
        true
    );
}

#[test]
fn related_type_sites_across_buffers() {
    // A type mismatch in one buffer names the declarations of the required
    // type, in that buffer, and of the expression's type, in the other, as
    // `relatedInformation`: only for a client that declares the capability
    // (LSP 3.17 PublishDiagnosticsClientCapabilities.relatedInformation).
    let a = "file:///a.vhd";
    let b = "file:///b.vhd";
    let session = |params: Value| {
        finish(vec![
            json!({"id":0,"method":"initialize","params":params}),
            open(
                b,
                "package p is type Bytes is range 0 to 7; constant n:Bytes:=2; end;",
            ),
            open(
                a,
                "use work.p.all; entity e is type Bits is range 0 to 7; constant m:Bits:=n; end;",
            ),
        ])
    };
    let published = |msgs: &[Value]| {
        msgs.iter()
            .rfind(|m| m["params"]["uri"] == a)
            .unwrap()["params"]["diagnostics"][0]
            .clone()
    };
    let at = |line: u32, start: u32, end: u32| {
        json!({"start":{"line":line,"character":start},"end":{"line":line,"character":end}})
    };
    let msgs = session(
        json!({"capabilities":{"textDocument":{"publishDiagnostics":{"relatedInformation":true}}}}),
    );
    let diag = published(&msgs);
    assert_eq!(diag["code"], "DT0302");
    assert_eq!(diag["range"], at(0, 72, 73));
    assert_eq!(
        diag["relatedInformation"],
        json!([
            {"location":{"uri":a,"range":at(0, 33, 37)},"message":"required type declared here"},
            {"location":{"uri":b,"range":at(0, 18, 23)},"message":"type of the expression declared here"},
        ])
    );
    let diag = published(&session(json!({})));
    assert_eq!(diag["code"], "DT0302");
    assert!(diag.get("relatedInformation").is_none());
}

#[test]
fn definition_follows_name_resolution() {
    // The literal is visible only through the implicit aliases of a type
    // alias (LRM 6.6.3), and the constant through a package instance:
    // navigation uses name resolution.
    let a = "file:///types.vhd";
    let b = "file:///user.vhd";
    let types = "package p is type state is (idle, busy); end;\n\
                 package q is alias st is work.p.state; end;\n\
                 package g is generic (n : integer); constant k : integer := n; end;";
    let user = "package i is new work.g generic map (n => 1);\n\
                use work.q.all; use work.i.all;\n\
                entity e is end;\n\
                architecture a of e is signal s : st := idle; constant c : integer := k; begin end;";
    let msgs = finish(vec![
        json!({"id":0,"method":"initialize","params":{}}),
        open(a, types),
        open(b, user),
        definition(b, 3, 41),
        definition(b, 3, 70),
        definition(b, 3, 34),
    ]);
    let jumps: Vec<&Value> = msgs.iter().filter(|m| m["id"] == "jump").collect();
    assert_eq!(
        jumps[0]["result"],
        json!({"uri":a,"range":{"start":{"line":0,"character":28},"end":{"line":0,"character":32}}})
    );
    assert_eq!(jumps[1]["result"]["uri"], a);
    assert_eq!(jumps[1]["result"]["range"]["start"]["line"], 2);
    assert_eq!(jumps[2]["result"]["range"]["start"]["line"], 1);
}

#[test]
fn full_sync_applies_whole_documents() {
    // A client that asks for full sync gets change kind 1 and sends whole
    // documents; each replaces the buffer and is published.
    let a = "file:///a.vhd";
    let msgs = finish(vec![
        json!({"id":0,"method":"initialize","params":{"initializationOptions":{"sync":"full"}}}),
        open(a, "package p is constant c : natural := -1; end;"),
        definition(a, 0, 0),
        json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":a,"version":2},"contentChanges":[{"text":"package p is constant c : natural := 1; end;"}]}}),
    ]);
    assert_eq!(
        msgs[0]["result"]["capabilities"]["textDocumentSync"],
        json!({"openClose":true,"change":1,"save":{"includeText":false}})
    );
    assert_eq!(msgs[1]["params"]["version"], 1);
    assert_eq!(msgs[1]["params"]["diagnostics"][0]["code"], "DT0400");
    assert_eq!(msgs[2]["id"], "jump");
    assert_eq!(msgs[3]["params"]["version"], 2);
    assert_eq!(msgs[3]["params"]["diagnostics"], json!([]));
}
