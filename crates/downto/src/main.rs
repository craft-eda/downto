//! Minimal host for the in-memory front end.
use downto::{Source, SourceId, lex, parse};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

fn run(path: &Path, parse_units: bool) -> io::Result<ExitCode> {
    let text = std::fs::read_to_string(path)?;
    let source = Source {
        id: SourceId(0),
        text: &text,
    };
    let mut stdout = BufWriter::new(io::stdout().lock());
    let diagnostics = if parse_units {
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
            writeln!(stdout, "{:?} {:?}", token.span.range, token.kind)?;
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
        (Some(command), Some(file), None) if command == "lex" || command == "parse" => {
            let path = Path::new(&file);
            match run(path, command == "parse") {
                Ok(status) => return status,
                Err(error) => {
                    let _ = writeln!(io::stderr(), "downto: {}: {error}", path.display());
                }
            }
        }
        _ => {
            let _ = writeln!(io::stderr(), "usage: downto <lex|parse> <file.vhd>");
        }
    }
    ExitCode::from(2)
}
