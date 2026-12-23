//! `downto lsp [--std=bundled|none] [--assume-lib LIB]... [--strict] [--]
//! [LIB=]PATH...`: the language server over standard input and output. The
//! files and libraries are named as for the batch actions.
use downto::api::StdLibraries;
use downto::serve::{self, Config, ProjectFile};
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

pub fn run(args: &[OsString]) -> Result<ExitCode, String> {
    let mut config = Config::default();
    let mut files: Vec<(String, PathBuf)> = Vec::new();
    let mut options = true;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let text = arg.to_str().filter(|_| options);
        if text == Some("--") {
            options = false;
        } else if text == Some("--strict") {
            config.strict = true;
        } else if let Some(value) = text.and_then(|t| {
            t.strip_prefix("--std=").or_else(|| {
                (t == "--std").then(|| args.next().and_then(|a| a.to_str()).unwrap_or(""))
            })
        }) {
            config.std = match value {
                "bundled" => StdLibraries::Bundled,
                "none" => StdLibraries::None,
                other => return Err(format!("--std takes bundled or none, not {other}")),
            };
        } else if text == Some("--assume-lib") {
            let lib = args.next().ok_or("--assume-lib needs a library name")?;
            let lib = lib.to_str().ok_or("--assume-lib needs a UTF-8 name")?;
            config.external_libraries.push(lib.to_owned());
        } else if let Some(lib) = text.and_then(|t| t.strip_prefix("--assume-lib=")) {
            config.external_libraries.push(lib.to_owned());
        } else if options && arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(crate::library_and_path(arg));
        }
    }
    if config.std == StdLibraries::Bundled
        && let Some(lib) = config
            .external_libraries
            .iter()
            .find(|l| matches!(l.to_ascii_lowercase().as_str(), "std" | "ieee"))
    {
        return Err(format!(
            "--assume-lib {lib} names a bundled library; add --std=none to supply it yourself"
        ));
    }
    for file in crate::read_files(files)? {
        // Diagnostics go to the file URI of the resolved path.
        let path = file
            .canonical
            .to_str()
            .ok_or_else(|| format!("{}: the path is not UTF-8", file.shown))?
            .to_owned();
        config.files.push(ProjectFile {
            library: file.library,
            path,
            text: file.text,
        });
    }
    let status = serve::run(config, io::stdin(), io::stdout().lock()).map_err(|e| e.to_string())?;
    Ok(ExitCode::from(status as u8))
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
            serve::frame::read(&mut data.as_bytes()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
}
