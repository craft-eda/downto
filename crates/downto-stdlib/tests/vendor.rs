//! The vendored IEEE files are byte-identical to the pinned upstream files:
//! every SHA-256 in `ieee-2008.sha256` matches the checked-out file and the
//! embedded copy, and the directory holds nothing else but NOTICE and
//! PROVENANCE.md.
use downto_stdlib::{IEEE_2008_FILES, ieee_2008};
use downto_testdata::sha256::sha256;
use std::path::Path;

fn crate_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// `(sha256, file name)` for every non-comment manifest line.
fn manifest() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(crate_dir().join("ieee-2008.sha256")).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (hash, path) = l.split_once("  ").unwrap();
            let name = path.rsplit('/').next().unwrap();
            (hash.to_string(), name.to_string())
        })
        .collect()
}

#[test]
fn vendored_files_match_the_manifest() {
    let entries = manifest();
    let vendor = crate_dir().join("vendor/ieee");
    for (hash, name) in &entries {
        let bytes = std::fs::read(vendor.join(name)).unwrap();
        assert_eq!(&sha256(&bytes), hash, "{name}");
    }
    let mut listed: Vec<_> = entries.iter().map(|(_, n)| n.as_str()).collect();
    listed.extend(["NOTICE", "PROVENANCE.md"]);
    listed.sort();
    let mut present: Vec<_> = std::fs::read_dir(&vendor)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    present.sort();
    assert_eq!(present, listed);
}

#[test]
fn embedded_files_match_the_manifest_in_analysis_order() {
    let entries = manifest();
    let vhdl: Vec<_> = entries
        .iter()
        .filter_map(|(h, n)| n.strip_suffix(".vhdl").map(|stem| (h, stem)))
        .collect();
    let stems: Vec<_> = vhdl.iter().map(|(_, s)| *s).collect();
    assert_eq!(stems, IEEE_2008_FILES);
    for (source, (hash, stem)) in ieee_2008().iter().zip(&vhdl) {
        assert_eq!(source.name, *stem);
        assert_eq!(source.library, "ieee");
        let bytes: Vec<u8> = source.text.chars().map(|c| c as u8).collect();
        assert!(source.text.chars().all(|c| (c as u32) < 256));
        assert_eq!(&sha256(&bytes), *hash, "{stem}");
    }
}

#[test]
fn provenance_lists_the_manifest_hashes() {
    let provenance =
        std::fs::read_to_string(crate_dir().join("vendor/ieee/PROVENANCE.md")).unwrap();
    for (hash, name) in manifest() {
        let row = provenance
            .lines()
            .find(|l| l.contains(&hash))
            .unwrap_or_else(|| panic!("{name} hash missing from PROVENANCE.md"));
        assert!(row.contains(&name), "{row}");
    }
}
