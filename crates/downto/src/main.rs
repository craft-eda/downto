//! Minimal host for the in-memory front end.
mod lsp;
use downto::{Session, Source, SourceId, binding::Base, lex, parse};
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

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(command), None, None) if command == "lsp" => {
            return lsp::run().unwrap_or_else(|e| {
                eprintln!("downto: {e}");
                ExitCode::from(2)
            });
        }
        (Some(command), Some(file), None)
            if command == "lex"
                || command == "parse"
                || command == "tree"
                || command == "check" =>
        {
            let path = Path::new(&file);
            match run(path, &command) {
                Ok(status) => return status,
                Err(error) => {
                    let _ = writeln!(io::stderr(), "downto: {}: {error}", path.display());
                }
            }
        }
        _ => {
            let _ = writeln!(
                io::stderr(),
                "usage: downto <lex|parse|tree|check> <file.vhd> | downto lsp"
            );
        }
    }
    ExitCode::from(2)
}
