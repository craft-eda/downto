//! Shared helpers: paths, temporary directories, output, reference tools and
//! child processes.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// `(tool, first line of --version must start with)`.
pub const PINNED: [(&str, &str); 2] = [("nvc", "nvc 1.23.1"), ("ghdl", "GHDL 6.1.0")];

/// The repository root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the repository root")
        .to_path_buf()
}

/// Value of an environment variable, if set and not empty.
pub fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// A temporary directory, removed with its contents on drop.
pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> std::io::Result<TempDir> {
        TempDir::new_in(&std::env::temp_dir(), "xtask.")
    }

    /// A new directory `PREFIX<unique>` in `parent`.
    pub fn new_in(parent: &Path, prefix: &str) -> std::io::Result<TempDir> {
        use std::sync::atomic::{AtomicU32, Ordering};
        static NEXT: AtomicU32 = AtomicU32::new(0);
        loop {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.subsec_nanos());
            let name = format!(
                "{prefix}{}{:x}{}",
                std::process::id(),
                nanos,
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = parent.join(name);
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(TempDir(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Gives up ownership: the directory is no longer removed on drop.
    pub fn keep(mut self) -> PathBuf {
        std::mem::take(&mut self.0)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

/// Where a command's report goes: the terminal, or a buffer that keeps
/// standard output and standard error interleaved.
pub struct Sink {
    buffer: Option<Vec<u8>>,
}

impl Sink {
    pub fn terminal() -> Sink {
        Sink { buffer: None }
    }

    pub fn buffer() -> Sink {
        Sink {
            buffer: Some(Vec::new()),
        }
    }

    pub fn out(&mut self, bytes: impl AsRef<[u8]>) {
        match &mut self.buffer {
            Some(b) => b.extend_from_slice(bytes.as_ref()),
            None => {
                let mut out = std::io::stdout().lock();
                let _ = out.write_all(bytes.as_ref());
                let _ = out.flush();
            }
        }
    }

    pub fn err(&mut self, bytes: impl AsRef<[u8]>) {
        match &mut self.buffer {
            Some(b) => b.extend_from_slice(bytes.as_ref()),
            None => {
                let _ = std::io::stderr().write_all(bytes.as_ref());
            }
        }
    }

    pub fn outln(&mut self, line: impl AsRef<str>) {
        self.out(format!("{}\n", line.as_ref()));
    }

    pub fn errln(&mut self, line: impl AsRef<str>) {
        self.err(format!("{}\n", line.as_ref()));
    }

    pub fn into_text(self) -> String {
        String::from_utf8_lossy(&self.buffer.unwrap_or_default()).into_owned()
    }
}

/// Lines of `bytes` without their `\n`, as `sed` and `grep` see them.
pub fn byte_lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut lines = body.split(|b| *b == b'\n');
    let empty = bytes.is_empty();
    std::iter::from_fn(move || if empty { None } else { lines.next() })
}

/// Each of the first `limit` lines of `log` prefixed by four spaces.
pub fn indent(log: &[u8], limit: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for line in byte_lines(log).take(limit) {
        out.extend_from_slice(b"    ");
        out.extend_from_slice(line);
        out.push(b'\n');
    }
    out
}

/// First line of `tool --version`, or empty if it cannot run.
pub fn tool_version(tool: &str) -> String {
    match Command::new(tool)
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
    {
        Ok(output) => String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .to_string(),
        Err(e) => {
            eprintln!("xtask: {tool}: {e}");
            String::new()
        }
    }
}

/// Prints `# VERSION` for each tool and checks it against [`PINNED`]. A
/// mismatch is an error unless `ALLOW_UNPINNED=1`.
pub fn check_versions(
    tools: &[&str],
    version: &dyn Fn(&str) -> String,
    sink: &mut Sink,
) -> Result<(), ()> {
    for tool in tools {
        let pinned = PINNED
            .iter()
            .find(|(t, _)| t == tool)
            .map(|(_, p)| *p)
            .expect("known tool");
        let found = version(tool);
        sink.outln(format!("# {found}"));
        if !found.starts_with(pinned) {
            if std::env::var("ALLOW_UNPINNED").as_deref() == Ok("1") {
                sink.errln(format!("# warning: expected {pinned}"));
            } else {
                sink.errln(format!(
                    "error: expected {pinned}; set ALLOW_UNPINNED=1 to override"
                ));
                return Err(());
            }
        }
    }
    Ok(())
}

/// Runs reference tools: the real programs, or fakes for a `--self-test`.
pub trait Tools {
    /// First line of `tool --version`.
    fn version(&self, tool: &str) -> String;
    /// Runs `tool args` in `cwd`, appending its output to `log`.
    fn run(&self, tool: &str, args: &[String], cwd: &Path, log: &Path, limit: Duration) -> Status;
}

/// The programs on `PATH`.
pub struct Installed;

impl Tools for Installed {
    fn version(&self, tool: &str) -> String {
        tool_version(tool)
    }

    fn run(&self, tool: &str, args: &[String], cwd: &Path, log: &Path, limit: Duration) -> Status {
        run_logged(tool, args, cwd, log, true, Some(limit))
    }
}

/// Crash reports of NVC and GHDL.
pub fn crash_pattern() -> regex::bytes::Regex {
    regex::bytes::Regex::new(
        "Bug occurred|INTERNAL_ERROR|Please report this bug|please report|Caught signal|\
         STORAGE_ERROR|raised [A-Z_.]+ :",
    )
    .unwrap()
}

/// How a child process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Exited(i32),
    /// Killed by a signal.
    Signalled,
    /// Killed after the time limit.
    TimedOut,
}

impl Status {
    pub fn success(self) -> bool {
        self == Status::Exited(0)
    }
}

/// Runs `program` in `cwd` with standard output and standard error written
/// to `log` (appended if `append`, else truncated). A program that cannot be
/// started exits with 127, as from a shell; one that outlives `limit` is
/// killed.
pub fn run_logged(
    program: &str,
    args: &[String],
    cwd: &Path,
    log: &Path,
    append: bool,
    limit: Option<Duration>,
) -> Status {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(log)
        .unwrap_or_else(|e| panic!("{}: {e}", log.display()));
    let spawned = file.try_clone().and_then(|stderr| {
        Command::new(program)
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::from(file))
            .stderr(Stdio::from(stderr))
            .spawn()
    });
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => {
            let mut file = OpenOptions::new().append(true).open(log).unwrap();
            let _ = writeln!(file, "xtask: cannot run {program}: {e}");
            return Status::Exited(127);
        }
    };
    let status = match limit {
        None => child.wait(),
        Some(limit) => {
            let deadline = Instant::now() + limit;
            let mut pause = Duration::from_millis(1);
            loop {
                match child.try_wait() {
                    Ok(Some(status)) => break Ok(status),
                    Ok(None) if Instant::now() >= deadline => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Status::TimedOut;
                    }
                    Ok(None) => {
                        std::thread::sleep(pause);
                        pause = (pause * 2).min(Duration::from_millis(20));
                    }
                    Err(e) => break Err(e),
                }
            }
        }
    };
    match status.map(|s| s.code()) {
        Ok(Some(code)) => Status::Exited(code),
        _ => Status::Signalled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indent_prefixes_and_limits_lines() {
        assert_eq!(indent(b"a\nb\nc", 2), b"    a\n    b\n");
        assert_eq!(indent(b"", 2), b"");
        assert_eq!(indent(b"\n", 2), b"    \n");
        assert_eq!(
            byte_lines(b"a\r\n\nb\n").collect::<Vec<_>>(),
            [&b"a\r"[..], b"", b"b"]
        );
    }

    #[test]
    fn temp_dirs_are_removed_on_drop() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().to_path_buf();
        std::fs::write(path.join("f"), "x").unwrap();
        drop(dir);
        assert!(!path.exists());
    }
}
