//! Minimal host for the in-memory front end.
mod lsp;
use downto::{Session, Source, SourceId, api, binding::Base, dump, lex, parse};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

fn run(path: &Path, command: &std::ffi::OsStr) -> io::Result<ExitCode> {
    let text = std::fs::read_to_string(path)?;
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
    Ok(if diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// `[LIB=]PATH`: a library prefix is a basic identifier before `=`.
fn library_and_path(arg: &str) -> (&str, &str) {
    if let Some((lib, path)) = arg.split_once('=')
        && lib.starts_with(|c: char| c.is_ascii_alphabetic())
        && lib.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return (lib, path);
    }
    ("work", arg)
}

/// `downto units [--assume-lib NAME]... [LIB=]PATH...`
fn units(args: &[String]) -> Result<ExitCode, String> {
    let mut external = Vec::new();
    let mut files = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--assume-lib" {
            external.push(
                args.next()
                    .ok_or("--assume-lib needs a library name")?
                    .as_str(),
            );
        } else if let Some(lib) = arg.strip_prefix("--assume-lib=") {
            external.push(lib);
        } else if arg.starts_with('-') {
            return Err(format!("unknown option {arg}"));
        } else {
            files.push(library_and_path(arg));
        }
    }
    if files.is_empty() {
        return Err("no source files".to_owned());
    }
    let mut session = api::Session::default();
    session.set_external_libraries(&external);
    let mut paths = Vec::new();
    for (index, (library, path)) in files.into_iter().enumerate() {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        session.set_file(SourceId(index as u32), path, library, text);
        paths.push(path);
    }
    let report = session.units();
    let write = || -> io::Result<()> {
        let mut stdout = BufWriter::new(io::stdout().lock());
        stdout.write_all(dump::units(&report).as_bytes())?;
        stdout.flush()?;
        let mut stderr = io::stderr().lock();
        for (path, d) in &report.diagnostics {
            writeln!(
                stderr,
                "{path}:{:?}: {}[{}]: {}",
                d.span.range, d.severity, d.code, d.message
            )?;
            for (span, note) in &d.related {
                let path = paths.get(span.source.0 as usize).unwrap_or(&"?");
                writeln!(stderr, "{path}:{:?}: note: {note}", span.range)?;
            }
        }
        Ok(())
    };
    write().map_err(|e| e.to_string())?;
    Ok(if report.diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

const USAGE: &str = "usage: downto <lex|parse|tree|check> <file.vhd>\n       downto units [--assume-lib LIB]... [LIB=]PATH...\n       downto lsp";

fn main() -> ExitCode {
    let args: Vec<String> = match std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect()
    {
        Ok(args) => args,
        Err(_) => {
            let _ = writeln!(io::stderr(), "downto: arguments must be UTF-8");
            return ExitCode::from(2);
        }
    };
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["lsp"] => {
            return lsp::run().unwrap_or_else(|e| {
                eprintln!("downto: {e}");
                ExitCode::from(2)
            });
        }
        ["units", rest @ ..] => match units(&args[1..1 + rest.len()]) {
            Ok(status) => return status,
            Err(error) => {
                let _ = writeln!(io::stderr(), "downto: {error}");
            }
        },
        [command @ ("lex" | "parse" | "tree" | "check"), file] => {
            let path = Path::new(file);
            match run(path, std::ffi::OsStr::new(command)) {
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
