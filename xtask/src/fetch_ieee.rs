//! `cargo xtask fetch-ieee [DEST | --check-vendored]`: fetch the IEEE VHDL
//! packages at the commit pinned in `crates/downto-stdlib/ieee-2008.sha256`
//! and verify every file against it.
//!
//! - `fetch-ieee [DEST]` fetches into DEST (default `target/ieee-2008`).
//! - `fetch-ieee --check-vendored` fetches into a temporary directory and
//!   compares with `crates/downto-stdlib/vendor/ieee`.
//!
//! Files are downloaded with `curl` into a staging directory next to DEST.
//! DEST is replaced by rename only after every file matches its recorded
//! SHA-256, so it never holds stale or partially verified files. A download
//! failure or mismatch exits nonzero and leaves DEST untouched. DEST may be
//! absent, an empty directory, or a directory written by an earlier run of
//! this command; anything else is refused. If the final rename fails, the
//! previous DEST is restored.
//!
//! The upstream LICENSE is checked to be the Apache License 2.0, printed, and
//! placed next to the files.
use crate::util::{TempDir, root};
use downto_testdata::sha256::sha256;
use std::path::{Path, PathBuf};
use std::process::Command;

const MARKER: &str = "Fetched by cargo xtask fetch-ieee. Not part of the downto repository.";

pub fn main(args: &[String]) -> i32 {
    let check_vendored = match args.first().map(String::as_str) {
        Some("--check-vendored") => true,
        Some(option) if option.starts_with('-') => {
            eprintln!("fetch-ieee: unknown option {option}");
            return 2;
        }
        _ => false,
    };
    match fetch(check_vendored, args.first().filter(|_| !check_vendored)) {
        Ok(()) => 0,
        Err(message) => {
            if !message.is_empty() {
                eprintln!("fetch-ieee: {message}");
            }
            1
        }
    }
}

/// The value of the `# KEY: VALUE` comment of `manifest`.
fn header<'a>(manifest: &'a str, key: &str) -> Option<&'a str> {
    manifest
        .lines()
        .find_map(|l| l.strip_prefix("# ")?.strip_prefix(key)?.strip_prefix(": "))
}

/// The 40-hex-digit commit of the `# commit:` line.
fn commit(manifest: &str) -> Option<&str> {
    let value = header(manifest, "commit")?;
    let hash = value.get(..40)?;
    hash.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        .then_some(hash)
}

/// The staging directory, and the destination unless only checking.
fn stage(
    check_vendored: bool,
    dest: Option<&String>,
) -> Result<(TempDir, Option<PathBuf>), String> {
    if check_vendored {
        let staging = TempDir::new().map_err(|e| e.to_string())?;
        return Ok((staging, None));
    }
    let dest = dest.map_or_else(|| root().join("target/ieee-2008"), PathBuf::from);
    let ours =
        std::fs::read_to_string(dest.join("SOURCE")).is_ok_and(|s| s.lines().any(|l| l == MARKER));
    let empty = std::fs::read_dir(&dest).is_ok_and(|mut d| d.next().is_none());
    if dest.exists() && !ours && !empty {
        return Err(format!(
            "{} is not empty and was not written by this command",
            dest.display()
        ));
    }
    let parent = match dest.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    std::fs::create_dir_all(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    let staging = TempDir::new_in(&parent, ".fetch-ieee.").map_err(|e| e.to_string())?;
    Ok((staging, Some(dest)))
}

fn fetch(check_vendored: bool, dest: Option<&String>) -> Result<(), String> {
    let stdlib = root().join("crates/downto-stdlib");
    let path = stdlib.join("ieee-2008.sha256");
    let manifest =
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (Some(repository), Some(commit)) = (header(&manifest, "repository"), commit(&manifest))
    else {
        return Err(format!(
            "{} lacks a repository or commit line",
            path.display()
        ));
    };
    let (staging, dest) = stage(check_vendored, dest)?;
    let staging_path = staging.path();

    println!("fetch-ieee: {repository} at {commit}");
    let mut failed = false;
    let mut files = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        let (expected, path) = line.split_once([' ', '\t']).unwrap_or((line, ""));
        let path = path.trim();
        if expected.is_empty() || expected.starts_with('#') {
            continue;
        }
        let name = path.rsplit('/').next().unwrap_or(path);
        let url = format!("{repository}/-/raw/{commit}/{path}");
        let target = staging_path.join(name);
        let downloaded = Command::new("curl")
            .args([
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--proto",
                "=https",
                "--output",
            ])
            .arg(&target)
            .arg(&url)
            .status()
            .is_ok_and(|s| s.success());
        if !downloaded {
            eprintln!("fetch-ieee: download failed: {url}");
            failed = true;
            continue;
        }
        let bytes = std::fs::read(&target).map_err(|e| format!("{}: {e}", target.display()))?;
        let actual = sha256(&bytes);
        if actual != expected {
            eprintln!("fetch-ieee: SHA-256 mismatch for {path}");
            eprintln!("  expected {expected}");
            eprintln!("  actual   {actual}");
            failed = true;
            continue;
        }
        println!("ok {actual}  {path}");
        files.push(name.to_string());
    }
    if failed {
        return Err("verification failed; nothing was written".into());
    }

    let license = std::fs::read_to_string(staging_path.join("LICENSE")).unwrap_or_default();
    if !license.contains("Apache License") || !license.contains("Version 2.0") {
        return Err("upstream LICENSE is not the expected Apache License 2.0".into());
    }
    println!("fetch-ieee: upstream licence:");
    for line in license.lines().take(3) {
        println!("  {}", line.trim_start_matches(' '));
    }

    let Some(dest) = dest else {
        return check(&stdlib.join("vendor/ieee"), staging_path, &files);
    };
    std::fs::write(
        staging_path.join("SOURCE"),
        format!(
            "{MARKER}\nrepository: {repository}\ncommit: {commit}\n\
             licence: see LICENSE (Apache License 2.0, as published upstream)\n"
        ),
    )
    .map_err(|e| e.to_string())?;
    set_mode(staging_path);
    install(staging, &dest)?;
    println!(
        "fetch-ieee: wrote {} verified files and SOURCE to {}",
        files.len(),
        dest.display()
    );
    Ok(())
}

#[cfg(unix)]
fn set_mode(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755));
}

#[cfg(not(unix))]
fn set_mode(_: &Path) {}

/// Compares the fetched `files` with the vendored copies.
fn check(vendored: &Path, staging: &Path, files: &[String]) -> Result<(), String> {
    let mut differ = false;
    for name in files {
        let fetched = std::fs::read(staging.join(name)).ok();
        if fetched.is_none() || fetched != std::fs::read(vendored.join(name)).ok() {
            eprintln!("fetch-ieee: vendored {name} differs from upstream");
            differ = true;
        }
    }
    let mut present: Vec<String> = std::fs::read_dir(vendored)
        .map_err(|e| format!("{}: {e}", vendored.display()))?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.'))
        .collect();
    present.sort();
    for name in present {
        if !files.contains(&name) && name != "NOTICE" && name != "PROVENANCE.md" {
            eprintln!("fetch-ieee: unexpected vendored file {name}");
            differ = true;
        }
    }
    if differ {
        return Err(String::new());
    }
    println!(
        "fetch-ieee: {} vendored files are identical to upstream",
        files.len()
    );
    Ok(())
}

/// Moves the verified staging directory to `dest`, keeping the previous
/// `dest` until the move succeeded.
fn install(staging: TempDir, dest: &Path) -> Result<(), String> {
    let mut previous = None;
    if dest.exists() {
        let mut name = staging.path().as_os_str().to_owned();
        name.push(".previous");
        let aside = PathBuf::from(name);
        std::fs::rename(dest, &aside).map_err(|e| format!("{}: {e}", dest.display()))?;
        previous = Some(aside);
    }
    let staging_path = staging.path().to_path_buf();
    if std::fs::rename(&staging_path, dest).is_err() {
        eprintln!(
            "fetch-ieee: could not move the verified files to {}",
            dest.display()
        );
        if let Some(previous) = &previous
            && std::fs::rename(previous, dest).is_err()
        {
            eprintln!(
                "fetch-ieee: the previous copy remains at {}",
                previous.display()
            );
        }
        return Err(String::new());
    }
    // The staging directory is now `dest`: do not remove it.
    staging.keep();
    if let Some(previous) = previous {
        let _ = std::fs::remove_dir_all(previous);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_headers() {
        let text = "# x\n# repository: https://h/r\n# commit: 16a012320947d378611cc7457f64ed76cb52bac4 (tag)\n";
        assert_eq!(header(text, "repository"), Some("https://h/r"));
        assert_eq!(
            commit(text),
            Some("16a012320947d378611cc7457f64ed76cb52bac4")
        );
        assert_eq!(commit("# commit: 16A0\n"), None);
    }

    #[test]
    fn install_replaces_dest_only_after_success() {
        let tmp = TempDir::new().unwrap();
        let dest = tmp.path().join("dest");
        std::fs::create_dir(&dest).unwrap();
        std::fs::write(dest.join("old"), "").unwrap();
        let staging = TempDir::new_in(tmp.path(), ".fetch-ieee.").unwrap();
        std::fs::write(staging.path().join("new"), "").unwrap();
        install(staging, &dest).unwrap();
        assert!(dest.join("new").exists() && !dest.join("old").exists());
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 1);
    }
}
