//! Minimal host for the in-memory front end.
mod lsp;
use downto::{Session, Source, SourceId, api, binding::Base, dump, lex, parse};
use std::ffi::{OsStr, OsString};
use std::io::{self, BufWriter, Write};
use std::mem::ManuallyDrop;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use downto::base::Severity;

/// The exit status of every action: 1 when any diagnostic is an error, 0
/// otherwise, so warnings and notes alone, such as the report LRM 9.2.3
/// requires of a legal design, leave it 0.
fn exit_status(severities: impl IntoIterator<Item = Severity>) -> ExitCode {
    if severities.into_iter().any(|s| s == Severity::Error) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// The session of one command line action. The process exits when the
/// action returns, and the operating system takes back the memory of the
/// analysis faster than dropping it would, so the session is never dropped.
fn action_session() -> ManuallyDrop<api::Session> {
    ManuallyDrop::new(api::Session::default())
}

/// Source text: UTF-8 when the bytes are valid UTF-8, otherwise ISO 8859-1
/// with each byte one character. Offsets count bytes of the decoded UTF-8
/// text, so a Latin-1 letter above 0x7F spans two.
fn read_source(path: &Path) -> io::Result<String> {
    let bytes = std::fs::read(path)?;
    Ok(String::from_utf8(bytes)
        .unwrap_or_else(|e| e.into_bytes().iter().map(|&b| char::from(b)).collect()))
}

fn run(path: &Path, command: &str) -> io::Result<ExitCode> {
    let text = read_source(path)?;
    let source = Source {
        id: SourceId(0),
        text: &text,
    };
    let mut stdout = BufWriter::new(io::stdout().lock());
    let mut checked = None;
    let diagnostics = if command == "check" {
        let mut session = Session::default();
        session.set_source(source.id, text.as_str());
        let bindings = session
            .bind(&[(source.id, "work")])
            .expect("one known source");
        for expr in &bindings.expressions {
            let ty = match &expr.expected.base {
                Base::Integer => "integer".to_string(),
                Base::Declared(span) => {
                    format!("{}@{}", &text[span.range.clone()], span.range.start)
                }
            };
            let decision = expr
                .resolution
                .map_or_else(|| "Unresolved".to_owned(), |r| format!("{r:?}"));
            writeln!(stdout, "{:?} {decision} : {ty}", expr.span.range)?;
        }
        let result = bindings.diagnostics.clone();
        checked = Some(bindings);
        result
    } else if command == "tree" {
        let result = parse(source);
        write!(stdout, "{}", downto::syntax::dump(&result.tree))?;
        result.diagnostics
    } else if command == "parse" {
        let result = parse(source);
        for unit in result.units {
            write!(
                stdout,
                "{:?} {:?} {}",
                unit.span.range, unit.kind, unit.name
            )?;
            if let Some(target) = unit.entity {
                write!(stdout, " of ")?;
                if let Some(lib) = unit.entity_library {
                    write!(stdout, "{}.", lib.text)?;
                }
                write!(stdout, "{}", target.text)?;
            }
            writeln!(stdout)?;
        }
        result.diagnostics
    } else {
        let result = lex(source);
        for token in result.tokens {
            write!(stdout, "{:?} {:?}", token.span.range, token.kind)?;
            if !token.kind.is_trivia() {
                write!(stdout, " ")?;
                for c in text[token.span.range].chars() {
                    if c.is_control() {
                        write!(stdout, "{}", c.escape_default())?;
                    } else {
                        write!(stdout, "{c}")?;
                    }
                }
            }
            writeln!(stdout)?;
        }
        result.diagnostics
    };
    stdout.flush()?;

    let mut stderr = io::stderr().lock();
    for diagnostic in &diagnostics {
        writeln!(
            stderr,
            "{}:{:?}: error[{}]: {}",
            path.display(),
            diagnostic.span.range,
            diagnostic.code,
            diagnostic.message
        )?;
        if let Some(b) = &checked {
            for (note, site) in b.related_types(diagnostic) {
                writeln!(stderr, "{}:{:?}: note: {note}", path.display(), site.range)?;
            }
        }
    }
    // The syntax layer's diagnostics are all errors.
    Ok(exit_status(diagnostics.iter().map(|_| Severity::Error)))
}

/// `[LIB=]PATH`: a library prefix is a basic identifier before `=`.
fn library_and_path(arg: &OsStr) -> (String, PathBuf) {
    if let Some((lib, path)) = arg.to_str().and_then(|a| a.split_once('='))
        && lib.starts_with(|c: char| c.is_ascii_alphabetic())
        && lib.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return (lib.to_ascii_lowercase(), PathBuf::from(path));
    }
    ("work".to_owned(), PathBuf::from(arg))
}

/// `downto units [--std=bundled|none] [--list-bundled] [--assume-lib NAME]...
/// [--strict] [--] [LIB=]PATH...`
fn units(args: &[OsString]) -> Result<ExitCode, String> {
    let mut std = api::StdLibraries::Bundled;
    let mut list_bundled = false;
    let mut external: Vec<String> = Vec::new();
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut options = true;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let text = arg.to_str();
        if options && text == Some("--") {
            options = false;
        } else if options && text == Some("--list-bundled") {
            list_bundled = true;
        } else if options && text == Some("--strict") {
            // Accepted for symmetry: the unit index has no deviation.
        } else if let Some(value) = text.filter(|_| options).and_then(|t| {
            t.strip_prefix("--std=").or_else(|| {
                (t == "--std").then(|| args.next().and_then(|a| a.to_str()).unwrap_or(""))
            })
        }) {
            std = match value {
                "bundled" => api::StdLibraries::Bundled,
                "none" => api::StdLibraries::None,
                other => return Err(format!("--std takes bundled or none, not {other}")),
            };
        } else if options && text == Some("--assume-lib") {
            let lib = args.next().ok_or("--assume-lib needs a library name")?;
            let lib = lib.to_str().ok_or("--assume-lib needs a UTF-8 name")?;
            external.push(lib.to_owned());
        } else if let Some(lib) = text
            .filter(|_| options)
            .and_then(|t| t.strip_prefix("--assume-lib="))
        {
            external.push(lib.to_owned());
        } else if options && arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(library_and_path(arg));
        }
    }
    if files.is_empty() {
        return Err("no source files".to_owned());
    }
    if std == api::StdLibraries::Bundled
        && let Some(lib) = external
            .iter()
            .find(|l| matches!(l.to_ascii_lowercase().as_str(), "std" | "ieee"))
    {
        return Err(format!(
            "--assume-lib {lib} names a bundled library; add --std=none to supply it yourself"
        ));
    }
    let external: Vec<&str> = external.iter().map(String::as_str).collect();
    let mut session = action_session();
    session.set_std(std);
    session.set_external_libraries(&external);
    // A file named again for the same library, under any spelling of its
    // path, is read once, at its first position.
    let mut seen = std::collections::BTreeSet::new();
    let mut paths = Vec::new();
    for (library, path) in files {
        let shown = path.to_string_lossy().into_owned();
        let fail = |e: io::Error| format!("{shown}: {e}");
        let canonical = std::fs::canonicalize(&path).map_err(fail)?;
        if !seen.insert((library.clone(), canonical)) {
            continue;
        }
        let text = read_source(&path).map_err(fail)?;
        session.set_file(SourceId(paths.len() as u32), &shown, &library, text);
        paths.push(shown);
    }
    let report = if list_bundled {
        session.all_units()
    } else {
        session.units()
    };
    let write = || -> io::Result<()> {
        let mut stdout = BufWriter::new(io::stdout().lock());
        stdout.write_all(dump::units(&report).as_bytes())?;
        stdout.flush()?;
        let mut stderr = io::stderr().lock();
        for (path, d) in by_source(&session, &report.diagnostics) {
            writeln!(
                stderr,
                "{path}:{:?}: {}[{}]: {}",
                d.span.range, d.severity, d.code, d.message
            )?;
            for (span, note) in &d.related {
                let path = session.path(span.source).unwrap_or_else(|| "?".into());
                writeln!(stderr, "{path}:{:?}: note: {note}", span.range)?;
            }
        }
        Ok(())
    };
    write().map_err(|e| e.to_string())?;
    Ok(exit_status(
        report.diagnostics.iter().map(|(_, d)| d.severity),
    ))
}

/// A file named on the command line, read.
struct ReadFile {
    library: String,
    /// The path as named.
    shown: String,
    canonical: PathBuf,
    text: String,
}

/// Files named on the command line, each read once per library under any
/// spelling of its path, at its first position.
fn read_files(files: Vec<(String, PathBuf)>) -> Result<Vec<ReadFile>, String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut read = Vec::new();
    for (library, path) in files {
        let shown = path.to_string_lossy().into_owned();
        let fail = |e: io::Error| format!("{shown}: {e}");
        let canonical = std::fs::canonicalize(&path).map_err(fail)?;
        if !seen.insert((library.clone(), canonical.clone())) {
            continue;
        }
        let text = read_source(&path).map_err(fail)?;
        read.push(ReadFile {
            library,
            shown,
            canonical,
            text,
        });
    }
    Ok(read)
}

/// Add the files named on the command line to a session, as
/// [`read_files`] reads them.
fn add_files(
    session: &mut api::Session,
    files: Vec<(String, PathBuf)>,
) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for file in read_files(files)? {
        session.set_file(
            SourceId(paths.len() as u32),
            &file.shown,
            &file.library,
            file.text,
        );
        paths.push(file.shown);
    }
    Ok(paths)
}

/// `downto hir [--unit LIB.NAME] [--bodies] [--digest] [--strict] [--] [LIB=]PATH...`
fn hir(args: &[OsString]) -> Result<ExitCode, String> {
    let mut filter = None;
    let mut bodies = false;
    let mut digest = false;
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut options = true;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let text = arg.to_str().filter(|_| options);
        let unit = if text == Some("--unit") {
            let unit = args.next().ok_or("--unit needs LIB.NAME")?;
            Some(unit.to_str().ok_or("--unit needs a UTF-8 name")?)
        } else {
            text.and_then(|t| t.strip_prefix("--unit="))
        };
        if let Some(unit) = unit {
            let (library, name) = unit
                .split_once('.')
                .filter(|(l, n)| !l.is_empty() && !n.is_empty())
                .ok_or_else(|| format!("--unit needs LIB.NAME, not {unit}"))?;
            filter = Some((library.to_owned(), name.to_owned()));
        } else if text == Some("--") {
            options = false;
        } else if text == Some("--bodies") {
            bodies = true;
        } else if text == Some("--digest") {
            digest = true;
        } else if text == Some("--strict") {
            // Accepted for symmetry: lowering has no deviation.
        } else if options && arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(library_and_path(arg));
        }
    }
    if files.is_empty() {
        return Err("no source files".to_owned());
    }
    let mut session = action_session();
    add_files(&mut session, files)?;
    let report = session.hir();
    let filter = filter.as_ref().map(|(l, n)| (l.as_str(), n.as_str()));
    let write = || -> io::Result<()> {
        let mut stdout = BufWriter::new(io::stdout().lock());
        stdout.write_all(dump::hir_with_digest(&report, filter, bodies, digest).as_bytes())?;
        stdout.flush()?;
        let mut stderr = io::stderr().lock();
        for (path, d) in by_source(&session, &report.diagnostics) {
            writeln!(
                stderr,
                "{path}:{:?}: {}[{}]: {}",
                d.span.range, d.severity, d.code, d.message
            )?;
        }
        Ok(())
    };
    write().map_err(|e| e.to_string())?;
    Ok(exit_status(
        report.diagnostics.iter().map(|(_, d)| d.severity),
    ))
}

/// `downto bind [--std=bundled|none] [--unit LIB.NAME] [--candidates] [--strict]
/// [--] [LIB=]PATH...`. With `--strict`, the deviations of the table of
/// decision 0033 are errors.
fn bind(args: &[OsString]) -> Result<ExitCode, String> {
    let mut std = api::StdLibraries::Bundled;
    let mut filter = None;
    let mut candidates = false;
    let mut strict = false;
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut options = true;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let text = arg.to_str().filter(|_| options);
        let unit = if text == Some("--unit") {
            let unit = args.next().ok_or("--unit needs LIB.NAME")?;
            Some(unit.to_str().ok_or("--unit needs a UTF-8 name")?)
        } else {
            text.and_then(|t| t.strip_prefix("--unit="))
        };
        if let Some(unit) = unit {
            let (library, name) = unit
                .split_once('.')
                .filter(|(l, n)| !l.is_empty() && !n.is_empty())
                .ok_or_else(|| format!("--unit needs LIB.NAME, not {unit}"))?;
            filter = Some((library.to_owned(), name.to_owned()));
        } else if text == Some("--") {
            options = false;
        } else if let Some(value) = text.and_then(|t| {
            t.strip_prefix("--std=").or_else(|| {
                (t == "--std").then(|| args.next().and_then(|a| a.to_str()).unwrap_or(""))
            })
        }) {
            std = match value {
                "bundled" => api::StdLibraries::Bundled,
                "none" => api::StdLibraries::None,
                other => return Err(format!("--std takes bundled or none, not {other}")),
            };
        } else if text == Some("--candidates") {
            candidates = true;
        } else if text == Some("--strict") {
            strict = true;
        } else if options && arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(library_and_path(arg));
        }
    }
    if files.is_empty() {
        return Err("no source files".to_owned());
    }
    let mut session = action_session();
    session.set_std(std);
    session.set_strict(strict);
    add_files(&mut session, files)?;
    let report = session.resolve(false);
    let filter = filter.as_ref().map(|(l, n)| (l.as_str(), n.as_str()));
    let write = || -> io::Result<()> {
        let mut stdout = BufWriter::new(io::stdout().lock());
        stdout.write_all(dump::bind(&report, filter, candidates).as_bytes())?;
        stdout.flush()?;
        let mut stderr = io::stderr().lock();
        for (path, d) in by_source(&session, &report.diagnostics) {
            writeln!(
                stderr,
                "{path}:{:?}: {}[{}]: {}",
                d.span.range, d.severity, d.code, d.message
            )?;
            for (span, note) in &d.related {
                let path = session.path(span.source).unwrap_or_else(|| "?".into());
                writeln!(stderr, "{path}:{:?}: note: {note}", span.range)?;
            }
        }
        Ok(())
    };
    write().map_err(|e| e.to_string())?;
    Ok(exit_status(
        report.diagnostics.iter().map(|(_, d)| d.severity),
    ))
}

/// A designator given on the command line. Operator symbols may be written
/// with or without their quotes, so `--overloads and` and `--overloads '"and"'`
/// both probe the operator `"and"`.
fn designator(text: &str) -> String {
    const OPERATORS: &[&str] = &[
        "and", "or", "nand", "nor", "xor", "xnor", "not", "abs", "mod", "rem", "sll", "srl", "sla",
        "sra", "rol", "ror",
    ];
    let word = text.to_ascii_lowercase();
    let symbol = !text.is_empty()
        && !text.starts_with(['"', '\\', '\''])
        && !text.starts_with(|c: char| c.is_alphanumeric());
    if symbol || OPERATORS.contains(&word.as_str()) {
        format!("\"{word}\"")
    } else {
        text.to_owned()
    }
}

/// What `types` prints: the declarations, the typed expressions or the
/// evaluated declarations.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dump {
    Types,
    Exprs,
    Eval,
    Static,
}

/// `downto types [--std=bundled|none] [--unit LIB.NAME] [--overloads NAME]...
/// [--strict] [--] [LIB=]PATH...`, and `downto exprs`, `downto eval` and `downto static`
/// with the same options, which print the typed expressions, the evaluated
/// declarations or the static classes instead of the declarations.
fn types(args: &[OsString], dump_kind: Dump) -> Result<ExitCode, String> {
    let mut std = api::StdLibraries::Bundled;
    let mut intrinsics = api::Intrinsics::On;
    let mut virtual_files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut filter = None;
    let mut probe: Vec<String> = Vec::new();
    let mut strict = false;
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut options = true;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let text = arg.to_str().filter(|_| options);
        let unit = if text == Some("--unit") {
            let unit = args.next().ok_or("--unit needs LIB.NAME")?;
            Some(unit.to_str().ok_or("--unit needs a UTF-8 name")?)
        } else {
            text.and_then(|t| t.strip_prefix("--unit="))
        };
        let overloads = if text == Some("--overloads") {
            let name = args.next().ok_or("--overloads needs a designator")?;
            Some(
                name.to_str()
                    .ok_or("--overloads needs a UTF-8 designator")?,
            )
        } else {
            text.and_then(|t| t.strip_prefix("--overloads="))
        };
        if let Some(unit) = unit {
            let (library, name) = unit
                .split_once('.')
                .filter(|(l, n)| !l.is_empty() && !n.is_empty())
                .ok_or_else(|| format!("--unit needs LIB.NAME, not {unit}"))?;
            filter = Some((library.to_owned(), name.to_owned()));
        } else if let Some(name) = overloads {
            probe.push(designator(name));
        } else if text == Some("--") {
            options = false;
        } else if let Some(value) = text.and_then(|t| {
            t.strip_prefix("--std=").or_else(|| {
                (t == "--std").then(|| args.next().and_then(|a| a.to_str()).unwrap_or(""))
            })
        }) {
            std = match value {
                "bundled" => api::StdLibraries::Bundled,
                "none" => api::StdLibraries::None,
                other => return Err(format!("--std takes bundled or none, not {other}")),
            };
        } else if text == Some("--strict") {
            strict = true;
        } else if dump_kind == Dump::Eval && text == Some("--no-intrinsics") {
            intrinsics = api::Intrinsics::Off;
        } else if let Some(spec) = text.filter(|_| dump_kind == Dump::Eval).and_then(|t| {
            t.strip_prefix("--file=").or_else(|| {
                (t == "--file").then(|| args.next().and_then(|a| a.to_str()).unwrap_or(""))
            })
        }) {
            // A file supplied to evaluation under a file logical name, read
            // once here; evaluation never reads the file system.
            let (name, path) = spec
                .split_once('=')
                .filter(|(n, p)| !n.is_empty() && !p.is_empty())
                .ok_or_else(|| format!("--file needs NAME=PATH, not {spec}"))?;
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            virtual_files.push((name.to_owned(), bytes));
        } else if options && arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(library_and_path(arg));
        }
    }
    if files.is_empty() {
        return Err("no source files".to_owned());
    }
    let mut session = action_session();
    session.set_std(std);
    session.set_strict(strict);
    session.set_intrinsics(intrinsics);
    for (name, bytes) in virtual_files {
        session.set_virtual_file(&name, Some(bytes.into()));
    }
    add_files(&mut session, files)?;
    let probe: Vec<&str> = probe.iter().map(String::as_str).collect();
    let evaluated = (dump_kind == Dump::Eval).then(|| session.eval(false));
    let full = match &evaluated {
        Some(e) => e.exprs.clone(),
        None if dump_kind == Dump::Static => session.statics(),
        None if dump_kind == Dump::Types => api::ExprsReport {
            types: session.types(false, &probe),
            ..api::ExprsReport::default()
        },
        None => session.exprs(false, &probe),
    };
    let report = &full.types;
    let filter = filter.as_ref().map(|(l, n)| (l.as_str(), n.as_str()));
    let write = || -> io::Result<()> {
        let mut stdout = BufWriter::new(io::stdout().lock());
        let text = match (dump_kind, &evaluated) {
            (Dump::Eval, Some(e)) => dump::eval(e, filter),
            (Dump::Exprs | Dump::Static, _) => dump::exprs(&full, filter),
            _ => dump::types(report, filter),
        };
        stdout.write_all(text.as_bytes())?;
        stdout.flush()?;
        let mut stderr = io::stderr().lock();
        for (path, d) in by_source(&session, &report.diagnostics) {
            writeln!(
                stderr,
                "{path}:{:?}: {}[{}]: {}",
                d.span.range, d.severity, d.code, d.message
            )?;
            for (span, note) in &d.related {
                let path = session.path(span.source).unwrap_or_else(|| "?".into());
                writeln!(stderr, "{path}:{:?}: note: {note}", span.range)?;
            }
        }
        Ok(())
    };
    write().map_err(|e| e.to_string())?;
    Ok(exit_status(
        report.diagnostics.iter().map(|(_, d)| d.severity),
    ))
}

/// The action that `elab` below runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Elab,
    Design,
    Word,
}

/// What `downto elab`, `downto design` and `downto word` print.
#[derive(Clone, Copy)]
enum Report {
    Text,
    Facts,
    Design,
    DesignJson,
}

/// `downto elab|design|word [--std=bundled|none] --top LIB.UNIT[(ARCH)]
/// [-g NAME=VALUE]... [--format=FORMAT] [--arch=sole|last] [--max-depth N]
/// [--max-instances N] [--max-work N] [--no-intrinsics] [--strict] [--] [LIB=]PATH...`,
/// FORMAT being text or facts for `elab`, and text or json for `design` and
/// `word`, which takes `--max-steps N` too.
fn elab(args: &[OsString], stage: Stage) -> Result<ExitCode, String> {
    let mut std = api::StdLibraries::Bundled;
    let mut top = None;
    let mut generics = Vec::new();
    let design = stage != Stage::Elab;
    let mut limits = api::WordLimits::default();
    let mut format = if design { Report::Design } else { Report::Text };
    let mut arch_default = api::ArchDefault::Sole;
    let mut max_depth = None;
    let mut max_instances = None;
    let mut max_work = None;
    let mut intrinsics = api::Intrinsics::On;
    let mut strict = false;
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut options = true;
    let mut args = args.iter();
    // `--name VALUE` or `--name=VALUE`.
    let value_of = |text: Option<&str>,
                    name: &str,
                    args: &mut std::slice::Iter<'_, OsString>|
     -> Result<Option<String>, String> {
        let Some(t) = text else {
            return Ok(None);
        };
        if t == name {
            let v = args.next().ok_or(format!("{name} needs a value"))?;
            return Ok(Some(
                v.to_str()
                    .ok_or(format!("{name} needs a UTF-8 value"))?
                    .to_owned(),
            ));
        }
        Ok(t.strip_prefix(name)
            .and_then(|r| r.strip_prefix('='))
            .map(str::to_owned))
    };
    while let Some(arg) = args.next() {
        let text = arg.to_str().filter(|_| options);
        if let Some(t) = value_of(text, "--top", &mut args)? {
            top = Some(t);
        } else if let Some(g) = value_of(text, "-g", &mut args)?.or_else(|| {
            text.and_then(|t| t.strip_prefix("-g"))
                .filter(|r| !r.is_empty())
                .map(str::to_owned)
        }) {
            let (name, value) = g
                .split_once('=')
                .filter(|(n, _)| !n.is_empty())
                .ok_or_else(|| format!("-g needs NAME=VALUE, not {g}"))?;
            generics.push((name.to_owned(), value.to_owned()));
        } else if let Some(f) = value_of(text, "--format", &mut args)? {
            format = match (f.as_str(), design) {
                ("text", false) => Report::Text,
                ("facts", false) => Report::Facts,
                (other, false) => {
                    return Err(format!("--format takes text or facts, not {other}"));
                }
                ("text", true) => Report::Design,
                ("json", true) => Report::DesignJson,
                (other, true) => return Err(format!("--format takes text or json, not {other}")),
            };
        } else if let Some(a) = value_of(text, "--arch", &mut args)? {
            arch_default = match a.as_str() {
                "sole" => api::ArchDefault::Sole,
                "last" => api::ArchDefault::LastInFileOrder,
                other => return Err(format!("--arch takes sole or last, not {other}")),
            };
        } else if let Some(n) = value_of(text, "--max-depth", &mut args)? {
            max_depth = Some(n.parse().map_err(|_| format!("--max-depth {n}"))?);
        } else if let Some(n) = value_of(text, "--max-instances", &mut args)? {
            max_instances = Some(n.parse().map_err(|_| format!("--max-instances {n}"))?);
        } else if let Some(n) = value_of(text, "--max-work", &mut args)? {
            max_work = Some(n.parse().map_err(|_| format!("--max-work {n}"))?);
        } else if stage == Stage::Word
            && let Some(n) = value_of(text, "--max-steps", &mut args)?
        {
            limits.max_steps = n.parse().map_err(|_| format!("--max-steps {n}"))?;
        } else if options && text == Some("--no-intrinsics") {
            intrinsics = api::Intrinsics::Off;
        } else if text == Some("--strict") {
            strict = true;
        } else if text == Some("--") {
            options = false;
        } else if let Some(value) = value_of(text, "--std", &mut args)? {
            std = match value.as_str() {
                "bundled" => api::StdLibraries::Bundled,
                "none" => api::StdLibraries::None,
                other => return Err(format!("--std takes bundled or none, not {other}")),
            };
        } else if options && arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(library_and_path(arg));
        }
    }
    if files.is_empty() {
        return Err("no source files".to_owned());
    }
    let top = top.ok_or("--top LIB.UNIT[(ARCH)] names the root")?;
    let (unit, arch) = match top.strip_suffix(')').and_then(|t| t.split_once('(')) {
        Some((u, a)) if !a.is_empty() => (u, Some(a.to_owned())),
        _ => (top.as_str(), None),
    };
    let (library, name) = unit
        .split_once('.')
        .filter(|(l, n)| !l.is_empty() && !n.is_empty())
        .ok_or_else(|| format!("--top needs LIB.UNIT[(ARCH)], not {top}"))?;
    let mut req = api::ElabRequest::new(library, name);
    req.architecture = arch;
    req.generics = generics;
    req.arch_default = arch_default;
    if let Some(n) = max_depth {
        req.max_depth = n;
    }
    if let Some(n) = max_instances {
        req.max_instances = n;
    }
    let mut session = action_session();
    session.set_std(std);
    session.set_strict(strict);
    session.set_intrinsics(intrinsics);
    session.set_max_work(max_work);
    add_files(&mut session, files)?;
    let (text, diagnostics) = if stage == Stage::Word {
        let report = session.word(&req, limits)?;
        let text = match format {
            Report::DesignJson => dump::word_json(&report),
            _ => dump::word(&report),
        };
        (text, report.diagnostics)
    } else if design {
        let report = session.design(&req)?;
        let text = match format {
            Report::DesignJson => dump::design_json(&report),
            _ => dump::design(&report),
        };
        (text, report.diagnostics)
    } else {
        let report = session.elab(&req)?;
        let text = match format {
            Report::Facts => dump::elab_facts(&report),
            _ => dump::elab(&report),
        };
        (text, report.diagnostics)
    };
    let write = || -> io::Result<()> {
        let mut stdout = BufWriter::new(io::stdout().lock());
        stdout.write_all(text.as_bytes())?;
        stdout.flush()?;
        let mut stderr = io::stderr().lock();
        for (path, d) in by_source(&session, &diagnostics) {
            writeln!(
                stderr,
                "{path}:{:?}: {}[{}]: {}",
                d.span.range, d.severity, d.code, d.message
            )?;
            for (span, note) in &d.related {
                let path = session.path(span.source).unwrap_or_else(|| "?".into());
                writeln!(stderr, "{path}:{:?}: note: {note}", span.range)?;
            }
        }
        Ok(())
    };
    write().map_err(|e| e.to_string())?;
    Ok(exit_status(diagnostics.iter().map(|(_, d)| d.severity)))
}

const USAGE: &str = "usage: downto <lex|parse|tree|check> <file.vhd>
       downto units [--std=bundled|none] [--list-bundled] [--assume-lib LIB]... [--strict] [--] [LIB=]PATH...
       downto hir [--unit LIB.NAME] [--bodies] [--digest] [--strict] [--] [LIB=]PATH...
       downto bind [--std=bundled|none] [--unit LIB.NAME] [--candidates] [--strict] [--] [LIB=]PATH...
       downto types [--std=bundled|none] [--unit LIB.NAME] [--overloads NAME]... [--strict] [--] [LIB=]PATH...
       downto exprs [--std=bundled|none] [--unit LIB.NAME] [--strict] [--] [LIB=]PATH...
       downto eval [--std=bundled|none] [--unit LIB.NAME] [--no-intrinsics] [--file NAME=PATH]... [--strict] [--] [LIB=]PATH...
       downto elab [--std=bundled|none] --top LIB.UNIT[(ARCH)] [-g NAME=VALUE]... [--format=text|facts]
                   [--arch=sole|last] [--max-depth N] [--max-instances N] [--max-work N] [--no-intrinsics]
                   [--strict] [--] [LIB=]PATH...
       downto design [--std=bundled|none] --top LIB.UNIT[(ARCH)] [-g NAME=VALUE]... [--format=text|json]
                   [--arch=sole|last] [--max-depth N] [--max-instances N] [--max-work N] [--no-intrinsics]
                   [--strict] [--] [LIB=]PATH...
       downto word [--std=bundled|none] --top LIB.UNIT[(ARCH)] [-g NAME=VALUE]... [--format=text|json]
                   [--arch=sole|last] [--max-depth N] [--max-instances N] [--max-work N] [--max-steps N]
                   [--no-intrinsics] [--strict] [--] [LIB=]PATH...
       downto static [--std=bundled|none] [--unit LIB.NAME] [--strict] [--] [LIB=]PATH...
       downto lsp [--std=bundled|none] [--assume-lib LIB]... [--strict] [--] [LIB=]PATH...";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let command = args.first().and_then(|a| a.to_str());
    match (command, args.len()) {
        (Some("lsp"), _) => match lsp::run(&args[1..]) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("units"), _) => match units(&args[1..]) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("bind"), _) => match bind(&args[1..]) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("types"), _) => match types(&args[1..], Dump::Types) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("exprs"), _) => match types(&args[1..], Dump::Exprs) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("eval"), _) => match types(&args[1..], Dump::Eval) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("elab"), _) => match elab(&args[1..], Stage::Elab) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("design"), _) => match elab(&args[1..], Stage::Design) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("word"), _) => match elab(&args[1..], Stage::Word) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("static"), _) => match types(&args[1..], Dump::Static) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some("hir"), _) => match hir(&args[1..]) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        (Some(command @ ("lex" | "parse" | "tree" | "check")), 2) => {
            let path = Path::new(&args[1]);
            match run(path, command) {
                Ok(status) => return status,
                Err(error) => {
                    let _ = writeln!(io::stderr(), "downto: {}: {error}", path.display());
                }
            }
        }
        _ => {
            let _ = writeln!(io::stderr(), "{USAGE}");
        }
    }
    ExitCode::from(2)
}

/// Diagnostics labelled with the path of the file their range lies in,
/// which may differ from the file of the unit that raised them, such as a
/// subprogram declaration without a body, reported from the package body
/// at the declaration. Sorted again by that path, position, code and
/// message; the order is otherwise the report's.
fn by_source<'a>(
    session: &api::Session,
    list: &'a [(std::sync::Arc<str>, api::Diagnostic)],
) -> Vec<(std::sync::Arc<str>, &'a api::Diagnostic)> {
    let mut out: Vec<(std::sync::Arc<str>, &api::Diagnostic)> = list
        .iter()
        .map(|(path, d)| {
            (
                session.path(d.span.source).unwrap_or_else(|| path.clone()),
                d,
            )
        })
        .collect();
    out.sort_by(|(pa, a), (pb, b)| {
        (pa, a.span.range.start, a.span.range.end, a.code, &a.message).cmp(&(
            pb,
            b.span.range.start,
            b.span.range.end,
            b.code,
            &b.message,
        ))
    });
    out
}
