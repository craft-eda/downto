//! Minimal host for the in-memory lexer.
use downto::{Source, SourceId, lex};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

fn run(path: &Path) -> io::Result<ExitCode> {
    let text = std::fs::read_to_string(path)?;
    let result = lex(Source {
        id: SourceId(0),
        text: &text,
    });
    let mut stdout = BufWriter::new(io::stdout().lock());
    for token in result.tokens {
        writeln!(stdout, "{:?} {:?}", token.span.range, token.kind)?;
    }
    stdout.flush()?;

    let mut stderr = io::stderr().lock();
    for diagnostic in &result.diagnostics {
        writeln!(
            stderr,
            "{}:{:?}: error[{}]: {}",
            path.display(),
            diagnostic.span.range,
            diagnostic.code,
            diagnostic.message
        )?;
    }
    Ok(if result.diagnostics.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(command), Some(file), None) if command == "lex" => {
            let path = Path::new(&file);
            match run(path) {
                Ok(status) => return status,
                Err(error) => {
                    let _ = writeln!(io::stderr(), "downto: {}: {error}", path.display());
                }
            }
        }
        _ => {
            let _ = writeln!(io::stderr(), "usage: downto lex <file.vhd>");
        }
    }
    ExitCode::from(2)
}
