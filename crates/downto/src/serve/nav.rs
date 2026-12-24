//! Navigation requests: definition and declaration, references, document
//! highlights, hover, document symbols and workspace symbols. See
//! docs/decisions/0048-language-server-navigation.md.
//!
//! Each answer comes from the name occurrences of [`api::Session::marks`],
//! memoised per design unit, and the defining names of their targets in the
//! current texts. References read an index from each target to the files
//! with an occurrence of it, which [`Server::publish`] keeps for the files
//! it checks: the files an edit can affect are those whose occurrences can
//! change.
use super::{File, FileId, Server, key_of_uri, position};
use crate::api::{self, Symbol, Target};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::Arc;

/// The requests of this module, which [`Server::handle`] answers after
/// publishing any change awaiting analysis, so that the index is fresh.
pub(super) const METHODS: &[&str] = &[
    "textDocument/definition",
    "textDocument/declaration",
    "textDocument/references",
    "textDocument/documentHighlight",
    "textDocument/hover",
    "textDocument/documentSymbol",
    "workspace/symbol",
];

/// The capabilities of these requests in the answer to `initialize`.
pub(super) fn capabilities(caps: &mut Value) {
    for name in [
        "definitionProvider",
        "declarationProvider",
        "referencesProvider",
        "documentHighlightProvider",
        "hoverProvider",
        "documentSymbolProvider",
        "workspaceSymbolProvider",
    ] {
        caps[name] = json!(true);
    }
}

impl Server {
    /// Answer a request of [`METHODS`]; `None` for bad parameters.
    pub(super) fn navigate(&mut self, method: &str, p: &Value) -> Option<Value> {
        if method == "textDocument/references" && !self.indexed {
            // The index is built at the first request that needs it, and
            // kept current from then on by each check.
            self.indexed = true;
            let ids: Vec<FileId> = self.files.keys().copied().collect();
            for id in ids {
                self.index(id);
            }
        }
        match method {
            "textDocument/definition" | "textDocument/declaration" => self.definition(p),
            "textDocument/references" => {
                let declarations = p["context"]["includeDeclaration"] == true;
                self.references(p, declarations)
            }
            "textDocument/documentHighlight" => self.highlights(p),
            "textDocument/hover" => self.hover(p),
            "textDocument/documentSymbol" => self.document_symbols(p),
            "workspace/symbol" => self.workspace_symbols(p),
            _ => None,
        }
    }

    /// The files of the open buffer a request names, and the byte its
    /// position names; `Ok(None)` for a document that is not open or a
    /// position outside its text, `Err` for bad parameters.
    fn at(&self, p: &Value) -> Result<Option<(Vec<FileId>, usize)>, ()> {
        let uri = p["textDocument"]["uri"].as_str().ok_or(())?;
        let (line, character) = position(&p["position"]).ok_or(())?;
        let Some(ids) = self
            .keys
            .get(&key_of_uri(uri))
            .filter(|ids| self.files[&ids[0]].version.is_some())
        else {
            return Ok(None);
        };
        let file = &self.files[&ids[0]];
        Ok(file
            .lines
            .exact_offset(&file.text, line, character)
            .map(|byte| (ids.clone(), byte)))
    }

    /// The occurrence at a request's position: the name whose range holds
    /// the byte, or else the name that ends there, as when the cursor
    /// follows a name. In a file named in several libraries it denotes what
    /// it denotes in any of them.
    fn occurrence(&self, p: &Value) -> Result<Option<(FileId, api::Occurrence)>, ()> {
        let Some((ids, byte)) = self.at(p)? else {
            return Ok(None);
        };
        let mut found: Option<api::Occurrence> = None;
        for &id in &ids {
            let Some(marks) = self.session.marks(id) else {
                continue;
            };
            let Some(o) = marks
                .at(byte)
                .or_else(|| byte.checked_sub(1).and_then(|b| marks.at(b)))
            else {
                continue;
            };
            match &mut found {
                None => found = Some(o.clone()),
                Some(f) if f.range == o.range => {
                    for t in &o.targets {
                        if !f.targets.contains(t) {
                            f.targets.push(t.clone());
                        }
                    }
                }
                Some(_) => {}
            }
        }
        Ok(found.map(|o| (ids[0], o)))
    }

    /// The targets with those they are in the other libraries of a file
    /// named in several: the declarations whose defining names lie where
    /// theirs do, so that references find the uses through every library.
    fn with_copies(&self, targets: &[Target]) -> Vec<Target> {
        let mut out = targets.to_vec();
        for t in targets {
            let Some(span) = self.session.target_span(t) else {
                continue;
            };
            let Some(ids) = self
                .files
                .get(&span.source)
                .and_then(|f| self.keys.get(&f.key))
            else {
                continue;
            };
            for &id in ids.iter().filter(|&&id| id != span.source) {
                let Some(marks) = self.session.marks(id) else {
                    continue;
                };
                if let Some(o) = marks.at(span.range.start).filter(|o| o.range == span.range) {
                    for c in &o.targets {
                        if !out.contains(c) {
                            out.push(c.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// The location of a target's defining name in a file of the session;
    /// None for one without a defining name or in a bundled file.
    fn location(&self, target: &Target) -> Option<Value> {
        let span = self.session.target_span(target)?;
        let file = self.files.get(&span.source)?;
        Some(json!({"uri":file.uri,"range":self.range(file, &span.range)}))
    }

    fn definition(&self, p: &Value) -> Option<Value> {
        let Some((_, o)) = self.occurrence(p).ok()? else {
            return Some(Value::Null);
        };
        let mut found: Vec<Value> = o.targets.iter().filter_map(|t| self.location(t)).collect();
        let mut seen = BTreeSet::new();
        found.retain(|v| seen.insert(v.to_string()));
        Some(match found.len() {
            0 => Value::Null,
            1 => found.pop().unwrap_or(Value::Null),
            _ => Value::Array(found),
        })
    }

    /// Every occurrence in the session's files that denotes one of the
    /// targets at the position, defining names only with `declarations`,
    /// by URI and position.
    fn references(&self, p: &Value, declarations: bool) -> Option<Value> {
        let Some((_, o)) = self.occurrence(p).ok()? else {
            return Some(Value::Null);
        };
        let targets = self.with_copies(&o.targets);
        let mut files: BTreeSet<FileId> = BTreeSet::new();
        for t in &targets {
            files.extend(self.refs.get(t).into_iter().flatten());
        }
        let mut found: Vec<(String, usize, Value)> = Vec::new();
        for id in files {
            let (Some(file), Some(marks)) = (self.files.get(&id), self.marks.get(&id)) else {
                continue;
            };
            for m in &marks.occurrences {
                if (declarations || !m.declaration) && m.targets.iter().any(|t| targets.contains(t))
                {
                    let range = self.range(file, &m.range);
                    found.push((
                        file.uri.clone(),
                        m.range.start,
                        json!({"uri":file.uri,"range":range}),
                    ));
                }
            }
        }
        found.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
        found.dedup_by(|b, a| a.2 == b.2);
        Some(Value::Array(found.into_iter().map(|(_, _, v)| v).collect()))
    }

    /// The occurrences in the document that denote one of the targets at the
    /// position, defining names included.
    fn highlights(&self, p: &Value) -> Option<Value> {
        let Some((id, o)) = self.occurrence(p).ok()? else {
            return Some(Value::Null);
        };
        let file = &self.files[&id];
        let marks = self.session.marks(id)?;
        let targets = self.with_copies(&o.targets);
        let list: Vec<Value> = marks
            .occurrences
            .iter()
            .filter(|m| m.targets.iter().any(|t| targets.contains(t)))
            .map(|m| json!({"range":self.range(file, &m.range),"kind":1}))
            .collect();
        Some(Value::Array(list))
    }

    fn hover(&self, p: &Value) -> Option<Value> {
        let Some((id, o)) = self.occurrence(p).ok()? else {
            return Some(Value::Null);
        };
        let groups: Vec<String> = o
            .targets
            .iter()
            .map(|t| self.session.hover(t).join("\n"))
            .filter(|s| !s.is_empty())
            .collect();
        if groups.is_empty() {
            return Some(Value::Null);
        }
        let file = &self.files[&id];
        Some(json!({
            "contents":{"kind":"plaintext","value":groups.join("\n\n")},
            "range":self.range(file, &o.range)
        }))
    }

    fn document_symbols(&self, p: &Value) -> Option<Value> {
        let uri = p["textDocument"]["uri"].as_str()?;
        let Some(&id) = self.keys.get(&key_of_uri(uri)).and_then(|ids| ids.first()) else {
            return Some(Value::Null);
        };
        let file = &self.files[&id];
        let symbols = self.session.symbols(id)?;
        Some(Value::Array(
            symbols
                .iter()
                .map(|s| self.document_symbol(file, s))
                .collect(),
        ))
    }

    fn document_symbol(&self, file: &File, s: &Symbol) -> Value {
        let mut v = json!({
            "name": s.name,
            "kind": s.kind as u8,
            "range": self.range(file, &s.range),
            "selectionRange": self.range(file, &s.selection),
        });
        if !s.children.is_empty() {
            v["children"] = Value::Array(
                s.children
                    .iter()
                    .map(|c| self.document_symbol(file, c))
                    .collect(),
            );
        }
        v
    }

    /// The symbols of every file of the session whose name contains the
    /// query, ignoring case, in file order and then in the order of each
    /// file's tree, each with the name of the symbol it lies in.
    fn workspace_symbols(&self, p: &Value) -> Option<Value> {
        let query = p["query"].as_str()?.to_lowercase();
        let mut out = Vec::new();
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for (&id, file) in &self.files {
            // A file named in several libraries is listed once.
            if !seen.insert(file.key.as_str()) {
                continue;
            }
            let Some(symbols) = self.session.symbols(id) else {
                continue;
            };
            self.flatten(file, &symbols, None, &query, &mut out);
        }
        Some(Value::Array(out))
    }

    fn flatten(
        &self,
        file: &File,
        symbols: &Arc<Vec<Symbol>>,
        container: Option<&str>,
        query: &str,
        out: &mut Vec<Value>,
    ) {
        let mut stack: Vec<(&Symbol, Option<&str>)> =
            symbols.iter().rev().map(|s| (s, container)).collect();
        while let Some((s, container)) = stack.pop() {
            if s.name.to_lowercase().contains(query) {
                let mut v = json!({
                    "name": s.name,
                    "kind": s.kind as u8,
                    "location": {"uri": file.uri, "range": self.range(file, &s.selection)},
                });
                if let Some(c) = container {
                    v["containerName"] = json!(c);
                }
                out.push(v);
            }
            stack.extend(s.children.iter().rev().map(|c| (c, Some(s.name.as_str()))));
        }
    }

    /// Record the occurrences of a file anew in the index of references,
    /// or forget them for a file that left the session.
    pub(super) fn index(&mut self, id: FileId) {
        let new = if self.files.contains_key(&id) {
            self.session.marks(id)
        } else {
            None
        };
        let old = self.marks.remove(&id);
        if let (Some(old), Some(new)) = (&old, &new)
            && (Arc::ptr_eq(old, new) || old == new)
        {
            self.marks.insert(id, old.clone());
            return;
        }
        // An edit that moves the names of a file, but changes none of what
        // they denote, leaves the index as it is.
        if let (Some(old), Some(new)) = (&old, &new)
            && targets(old).eq(targets(new))
        {
            self.marks.insert(id, new.clone());
            return;
        }
        if let Some(old) = old {
            for t in targets(&old) {
                if let Some(set) = self.refs.get_mut(t) {
                    set.remove(&id);
                    if set.is_empty() {
                        self.refs.remove(t);
                    }
                }
            }
        }
        if let Some(new) = new {
            for t in targets(&new) {
                if !self.refs.get(t).is_some_and(|s| s.contains(&id)) {
                    self.refs.entry(t.clone()).or_default().insert(id);
                }
            }
            self.marks.insert(id, new);
        }
    }
}

fn targets(marks: &api::Marks) -> impl Iterator<Item = &Target> {
    marks.occurrences.iter().flat_map(|o| o.targets.iter())
}
