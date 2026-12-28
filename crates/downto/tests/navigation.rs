//! The language server's navigation against the batch actions: every name
//! use that `bind` resolves gets the declaration binding or typing gives
//! it, definition answers each occurrence with its targets, and references
//! are the exact inverse of definition, over every corpus design and every
//! lit fixture. The scripted sessions are the fixtures of
//! `tests/lit/serve/navigation`.
mod common;

use common::lsp;
use common::pool;
use downto::SourceId;
use downto::api::{Category, Session, Target};
use downto::resolve::{Def, Res, ResolvedUse};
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
        let mut parts = common::edits::fixture_parts(&text);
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
    defaults: usize,
    vias: usize,
    checked: usize,
    /// Typing choices in the pathnames of external names.
    external: usize,
    /// Occurrences of overloadable declarations in no expression typing
    /// chose an overload for.
    unchosen: usize,
    /// Overloads typing chose that no occurrence denotes, by the class
    /// that explains it.
    allowed: Vec<(&'static str, String)>,
    missing: Vec<String>,
    wrong: Vec<String>,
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
    // The use that names the declaration at the end of a chain of aliases:
    // the last name before the semicolon of each alias declaration.
    let denoted_component = |first: &ResolvedUse| -> ResolvedUse {
        let mut at = first.clone();
        while at.text.ends_with("@alias") {
            let span = at.target.clone().expect("a declared alias");
            let f = file_of(span.source);
            let rest = &files[f].2[span.range.end..];
            let end = span.range.end + rest.find(';').expect("a whole alias declaration");
            at = report
                .units
                .iter()
                .filter(|unit| file_of(unit.file) == f)
                .flat_map(|unit| &unit.uses)
                .find(|u| u.range.end == end)
                .expect("the name of the alias declaration")
                .clone();
        }
        at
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
                Res::Def(d) => {
                    let want = Target::Def(d.clone()).plain();
                    match d {
                        // `bind` prints no location for the alternative of
                        // a generate statement; its label is the defining
                        // name.
                        Def::Alternative(_, label) => {
                            let span = session.target_span(&want).expect(&what);
                            let file = &files[file_of(span.source)].2;
                            assert_eq!(
                                downto::base::Name::new(&file[span.range.clone()]),
                                *label,
                                "{what}"
                            );
                        }
                        _ => assert_eq!(session.target_span(&want), u.target, "{what}"),
                    }
                    let want = declared(want);
                    assert_eq!(found.len(), 1, "{what}: {found:?}");
                    match (&found[0].targets[0], d) {
                        // The predefined operations of a type: the occurrence
                        // names the one typing chose (checked in part 2).
                        (Target::Implicit(t, _), Def::Implicit(of)) => {
                            counts.typed += 1;
                            // Through an instance: those of the actual.
                            if of.instance.is_none() {
                                let downto::ty::Ty::Decl(k) = t else {
                                    panic!("{what}: {t:?}");
                                };
                                assert_eq!(Target::Def(Def::Implicit(k.clone())), want, "{what}");
                            }
                        }
                        (t, _) => assert_eq!(*t, want, "{what}"),
                    }
                    // An instance of a component also names the entity of
                    // its default binding, which has the component's name;
                    // so does one that names the component by an alias,
                    // whatever the alias is called.
                    if let [_, entity] = found[0].targets.as_slice() {
                        counts.defaults += 1;
                        let text = session.describe_target(entity, "");
                        let component = denoted_component(u);
                        assert!(component.text.ends_with("@component"), "{what}: {component:?}");
                        assert!(
                            text.ends_with(&format!(".{}@entity", component.name.as_str())),
                            "{what}: {text}"
                        );
                    } else {
                        assert_eq!(found[0].targets.len(), 1, "{what}");
                    }
                    assert!(
                        matches!(u.category, Category::Declaration | Category::Label),
                        "{what}"
                    );
                }
                Res::Formal(Some(d)) => {
                    let want = declared(Target::Def(d.clone()).plain());
                    assert_eq!(found.len(), 1, "{what}: {found:?}");
                    assert_eq!(found[0].targets, vec![want], "{what}");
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
                            Target::Implicit(downto::ty::Ty::Decl(k), _)
                                if candidates.contains(&Target::Def(Def::Implicit(k.clone()))) =>
                            {
                                true
                            }
                            // Package STANDARD declares those of the
                            // universal types beside those of its own.
                            Target::Implicit(
                                downto::ty::Ty::UniversalInteger | downto::ty::Ty::UniversalReal,
                                _,
                            ) if ds.iter().any(|d| {
                                let Def::Implicit(k) = d else { return false };
                                let text = session.describe_target(&Target::Def(d.clone()), "");
                                k.instance.is_none() && text.contains("std.standard.")
                            }) =>
                            {
                                true
                            }
                            // Those of a generic type seen through an
                            // instance are the operations of its actual.
                            Target::Implicit(..) => ds
                                .iter()
                                .any(|d| matches!(d, Def::Implicit(k) if k.instance.is_some())),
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
    // 2. Every overload typing chose has an occurrence in the expression
    //    that denotes it, and every occurrence of a subprogram, enumeration
    //    literal or predefined operation denotes what the innermost such
    //    expression chose. What typing chose is what `downto exprs` names
    //    after `via`.
    let exprs = session.exprs(false, &[]);
    let mut via_lines: BTreeMap<(String, usize, usize), BTreeSet<String>> = BTreeMap::new();
    for unit in &exprs.units {
        for line in &unit.lines {
            if let Some((range, via)) = via_of(line) {
                via_lines
                    .entry((unit.path.to_string(), range.start, range.end))
                    .or_default()
                    .insert(via);
            }
        }
    }
    for (f, m) in marks.iter().enumerate() {
        if first[files[f].0.as_str()] != f {
            continue;
        }
        let path = format!("/work/{}", files[f].0);
        let choices = session.typing_choices(downto::SourceId(f as u32)).unwrap();
        let occs: Vec<_> = m.occurrences.iter().filter(|o| !o.declaration).collect();
        for c in &choices {
            counts.vias += 1;
            let (range, chose) = (&c.range, &c.target);
            let text = session.overload_text(chose).unwrap();
            // `downto exprs` leaves the pathnames of external names out.
            if c.external {
                counts.external += 1;
            } else {
                let lines = via_lines.get(&(path.clone(), range.start, range.end));
                assert!(
                    lines.is_some_and(|l| l.contains(&text)),
                    "{name}: {path} {range:?}: typing chose {text}, exprs prints {lines:?}"
                );
            }
            let plain = chose.clone().plain();
            let mut class = None;
            for o in occs
                .iter()
                .filter(|o| o.range.start >= range.start && o.range.end <= range.end)
            {
                for t in &o.targets {
                    if *t == plain {
                        class = Some("chosen");
                    } else if class.is_none()
                        && session.alias_target(t).is_some_and(|a| aliases(session, a, chose))
                    {
                        class = Some("alias");
                    }
                }
            }
            let what = format!("{name}: {} {range:?} via {text}", files[f].0);
            match class {
                Some("chosen") => {}
                Some(c) => counts.allowed.push((c, what)),
                _ => counts.missing.push(what),
            }
        }
        for o in &occs {
            let [t] = o.targets.as_slice() else {
                continue;
            };
            let overloadable = match t {
                Target::Implicit(..) => true,
                Target::Def(Def::Decl(_)) => {
                    let text = session.describe_target(t, "");
                    ["@function", "@procedure", "@literal"].iter().any(|k| text.ends_with(k))
                }
                _ => false,
            };
            if !overloadable {
                continue;
            }
            let Some(c) = choices
                .iter()
                .filter(|c| c.range.start <= o.range.start && o.range.end <= c.range.end)
                .min_by_key(|c| c.range.end - c.range.start)
            else {
                counts.unchosen += 1;
                continue;
            };
            counts.checked += 1;
            if *t != c.target.clone().plain() {
                counts.wrong.push(format!(
                    "{name}: {} {:?} denotes {}, typing chose {}",
                    files[f].0,
                    o.range,
                    session.overload_text(t).unwrap_or_default(),
                    session.overload_text(&c.target).unwrap_or_default()
                ));
            }
        }
    }
    // 3. Definition answers each occurrence with the defining names of its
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
    // 4. References at a defining name are the occurrences whose definition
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
    let vias: usize = counts.iter().map(|c| c.vias).sum();
    let checked: usize = counts.iter().map(|c| c.checked).sum();
    let defaults: usize = counts.iter().map(|c| c.defaults).sum();
    let external: usize = counts.iter().map(|c| c.external).sum();
    let unchosen: usize = counts.iter().map(|c| c.unchosen).sum();
    let missing: Vec<&String> = counts.iter().flat_map(|c| &c.missing).collect();
    let wrong: Vec<&String> = counts.iter().flat_map(|c| &c.wrong).collect();
    let mut allowed: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
    for c in &counts {
        for (class, what) in &c.allowed {
            allowed.entry(class).or_default().push(what);
        }
    }
    // Every overload typing chose has an occurrence that denotes it, but for
    // the classes the specification lists (SV2.2): a name that denotes an
    // alias navigates to the alias, where typing went through the
    // subprogram it aliases.
    assert!(missing.is_empty(), "{} chosen overloads without an occurrence: {missing:#?}", missing.len());
    assert!(wrong.is_empty(), "{} occurrences against typing: {wrong:#?}", wrong.len());
    let classes: Vec<&str> = allowed.keys().copied().collect();
    assert_eq!(classes, ["alias"], "{allowed:#?}");
    // The fixtures of aliases of operators have one in most of their lines.
    let aliases = allowed["alias"].iter().filter(|w| !w.contains("/alias_of_operator_")).count();
    assert!(
        uses > 80_000
            && typed > 9_000
            && targets > 18_000
            && vias > 25_000
            && checked > 25_000
            && defaults > 100
            && external > 0
            && aliases < 100,
        "uses {uses} typed {typed} targets {targets} vias {vias} checked {checked} \
         defaults {defaults} external {external} unchosen {unchosen} aliases {aliases}"
    );
    eprintln!(
        "uses {uses} typed {typed} targets {targets} vias {vias} checked {checked} \
         defaults {defaults} external {external} unchosen {unchosen} aliases {aliases}"
    );
}

/// A declaration is located at its own name, whichever tokens of a type
/// before it are missing: a unit after one without a name too, and the
/// literals and units of a type without one.
#[test]
fn declarations_are_located_at_their_names_beside_missing_ones() {
    let source = "package p is
  type phys is range 0 to 1000 units u1; u10 = 10 u1; u100 = 10 u10; end units;
  type enum is (red, 'g', blue);
  type rec is record a, b : bit; c : enum; end record;
  type words is array (natural range <>) of rec;
  constant x, y : phys := 2 u10;
  procedure q(r, s : in enum; signal t : in phys);
end package;
";
    let mut tokens: Vec<std::ops::Range<usize>> = Vec::new();
    for (i, c) in source.char_indices().filter(|(_, c)| !c.is_whitespace()) {
        let word = |c: char| c.is_alphanumeric() || c == '\'';
        match tokens.last_mut() {
            Some(t) if t.end == i && word(c) && source[..i].ends_with(word) => t.end += 1,
            _ => tokens.push(i..i + 1),
        }
    }
    // Every token missing, and every two of four neighbours.
    let mut cases = vec![Vec::new()];
    for i in 0..tokens.len() {
        cases.push(vec![i]);
        cases.extend((i + 1..tokens.len().min(i + 4)).map(|j| vec![i, j]));
    }
    let located = |missing: &[usize]| {
        let mut text = source.to_owned();
        for &i in missing.iter().rev() {
            text.replace_range(tokens[i].clone(), "");
        }
        let mut session = Session::default();
        session.set_file(SourceId(0), "t.vhd", "work", text.clone());
        let marks = session.marks(SourceId(0)).unwrap();
        let mut found = BTreeSet::new();
        for o in marks.occurrences.iter().filter(|o| o.declaration) {
            for t in &o.targets {
                let Target::Def(Def::Decl(k)) = t else { continue };
                let at = session.target_span(t).unwrap().range;
                assert_eq!(at, o.range, "{}\n{text}", k.name);
                assert_eq!(text[at].to_lowercase(), k.name.as_str(), "located at another name\n{text}");
                found.insert(k.name.to_string());
            }
        }
        found
    };
    let names = |missing: &[usize]| located(missing).into_iter().collect::<Vec<_>>().join(" ");
    let all = "'g' a b blue c enum phys q r rec red s t u1 u10 u100 words x y";
    assert_eq!(names(&[]), all);
    let at = |name: &str| tokens.iter().position(|t| source[t.clone()] == *name).unwrap();
    // The others keep their declarations.
    for name in ["u1", "phys", "enum", "red"] {
        let rest: Vec<&str> = all.split(' ').filter(|n| *n != name).collect();
        assert_eq!(names(&[at(name)]), rest.join(" "), "without {name}");
    }
    for case in &cases {
        located(case);
    }
}

/// The range and the overload of a line of `downto exprs` that names what
/// typing chose after `via`; not a condition operator's line.
fn via_of(line: &str) -> Option<(std::ops::Range<usize>, String)> {
    let line = line.trim_start();
    let (range, rest) = line.split_once(' ')?;
    let (start, end) = range.split_once("..")?;
    let (_, what) = rest.rsplit_once(" : ")?;
    if what.starts_with("condition via ") {
        return None;
    }
    let (_, via) = what.split_once(" via ")?;
    Some((start.parse().ok()?..end.parse().ok()?, via.to_owned()))
}

/// Whether an alias whose name with a signature denotes `aliased` denotes
/// what typing chose: the same overload, or, for an alias of an operation
/// seen through an instance, the operation of the same designator there: of
/// the actual of a generic type (LRM 6.5.3), or of the same type, which can
/// have other operations beside it than in the generic package, with
/// parameters of the type in the same places.
fn aliases(session: &downto::api::Session, aliased: Target, chose: &Target) -> bool {
    let aliased = aliased.plain();
    let plain = chose.clone().plain();
    if aliased == plain {
        return true;
    }
    let (Target::Implicit(downto::ty::Ty::Decl(k), _), Target::Implicit(of, _)) = (&aliased, &plain) else {
        return false;
    };
    let generic = session.describe_target(&Target::Def(Def::Decl(k.clone())), "");
    // The designator, and for each parameter whether it is of the type.
    let operation = |t: &Target| {
        let text = session.overload_text(t)?;
        let (designator, rest) = text.strip_prefix("implicit ")?.split_once(" [")?;
        let (parameters, ty) = rest.split_once("] of ")?;
        let own: Vec<bool> = parameters.split(", ").map(|p| p == ty).collect();
        Some((designator.to_owned(), own))
    };
    let (Some(a), Some(c)) = (operation(&aliased), operation(chose)) else {
        return false;
    };
    if *of == downto::ty::Ty::Decl(k.clone()) {
        a == c
    } else {
        generic.ends_with("@generic-type") && a.0 == c.0
    }
}
