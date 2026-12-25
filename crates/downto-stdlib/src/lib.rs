//! VHDL-2008 standard library source text for downto.
//!
//! This crate supplies source text and static data only. It does not lex,
//! parse or analyse.
//! [`std_2008`] returns the project-authored STD packages and [`ieee_2008`]
//! the IEEE packages vendored unmodified under the Apache License 2.0 in
//! `vendor/ieee`. [`ieee_contexts_2008`] returns the project-authored context
//! declarations of library IEEE. All are embedded at build time.
//! [`load_ieee_2008`] reads the vendored IEEE files from a directory supplied
//! by the host instead.
//! [`content_hash`] gives later stages a stable source identity.
//!
//! Each embedded file also carries a manifest, [`StdSource::units`]: the
//! design units it declares, so an analyser can index a library without
//! parsing every file. The analyser's tests check every manifest against its
//! parse.
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// One embedded standard library design file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StdSource {
    /// Logical library, `std` or `ieee`.
    pub library: &'static str,
    /// File stem, such as `textio` or `numeric_std-body`.
    pub name: &'static str,
    /// Path relative to the crate root, such as `std/2008/textio.vhd` or
    /// `vendor/ieee/numeric_std-body.vhdl`.
    pub path: &'static str,
    /// UTF-8 text. Each scalar denotes the ISO 8859-1 character with that code.
    pub text: &'static str,
    /// The design units of the file, in source order.
    pub units: &'static [DesignUnit],
}

/// The kind of a design unit listed in a manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Entity,
    Architecture,
    Package,
    PackageBody,
    PackageInstance,
    Configuration,
    Context,
}

/// One design unit of an embedded file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DesignUnit {
    pub kind: UnitKind,
    /// The unit's name in lower case; for a package body, its package.
    pub name: &'static str,
    /// The entity of an architecture in lower case, without a library.
    pub entity: Option<&'static str>,
}

const fn package(name: &'static str) -> DesignUnit {
    DesignUnit {
        kind: UnitKind::Package,
        name,
        entity: None,
    }
}

const fn body(name: &'static str) -> DesignUnit {
    DesignUnit {
        kind: UnitKind::PackageBody,
        name,
        entity: None,
    }
}

const fn instance(name: &'static str) -> DesignUnit {
    DesignUnit {
        kind: UnitKind::PackageInstance,
        name,
        entity: None,
    }
}

const fn context(name: &'static str) -> DesignUnit {
    DesignUnit {
        kind: UnitKind::Context,
        name,
        entity: None,
    }
}

/// One standard library design file read from the host's directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedSource {
    /// Logical library, always `ieee`.
    pub library: &'static str,
    /// File stem, such as `numeric_std-body`.
    pub name: &'static str,
    /// The file that was read.
    pub path: PathBuf,
    /// The file decoded as ISO 8859-1, so each byte becomes one scalar.
    pub text: String,
}

macro_rules! std_source {
    ($name:literal, $units:expr) => {
        StdSource {
            library: "std",
            name: $name,
            path: concat!("std/2008/", $name, ".vhd"),
            text: include_str!(concat!("../std/2008/", $name, ".vhd")),
            units: $units,
        }
    };
}

static STD_2008: [StdSource; 3] = [
    std_source!("standard", &[package("standard")]),
    std_source!("textio", &[package("textio"), body("textio")]),
    std_source!("env", &[package("env"), body("env")]),
];

/// STD.STANDARD, STD.TEXTIO and STD.ENV for VHDL-2008, in analysis order.
pub fn std_2008() -> &'static [StdSource] {
    &STD_2008
}

macro_rules! context_source {
    ($name:literal) => {
        StdSource {
            library: "ieee",
            name: $name,
            path: concat!("ieee/2008/", $name, ".vhd"),
            text: include_str!(concat!("../ieee/2008/", $name, ".vhd")),
            units: &[context($name)],
        }
    };
}

static CONTEXTS_2008: [StdSource; 2] = [
    context_source!("ieee_bit_context"),
    context_source!("ieee_std_context"),
];

/// The standard context declarations IEEE.IEEE_BIT_CONTEXT and
/// IEEE.IEEE_STD_CONTEXT (LRM 16.9), written by the project because the
/// upstream of [`ieee_2008`] publishes none. They name packages of
/// [`ieee_2008`], so they follow them in analysis order.
pub fn ieee_contexts_2008() -> &'static [StdSource] {
    &CONTEXTS_2008
}

macro_rules! ieee_files {
    ($($name:literal => [$($unit:expr),*]),* $(,)?) => {
        /// File stems of the IEEE packages in a valid analysis order.
        ///
        /// Each body directly follows its declaration. The files are named
        /// `<stem>.vhdl`, as published upstream.
        pub const IEEE_2008_FILES: [&str; 22] = [$($name),*];

        static IEEE_2008_BYTES: [&[u8]; 22] =
            [$(include_bytes!(concat!("../vendor/ieee/", $name, ".vhdl"))),*];

        static IEEE_2008_UNITS: [&[DesignUnit]; 22] = [$(&[$($unit),*]),*];
    };
}

ieee_files![
    "std_logic_1164" => [package("std_logic_1164")],
    "std_logic_1164-body" => [body("std_logic_1164")],
    "std_logic_textio" => [package("std_logic_textio")],
    "numeric_std" => [package("numeric_std")],
    "numeric_std-body" => [body("numeric_std")],
    "numeric_std_unsigned" => [package("numeric_std_unsigned")],
    "numeric_std_unsigned-body" => [body("numeric_std_unsigned")],
    "numeric_bit" => [package("numeric_bit")],
    "numeric_bit-body" => [body("numeric_bit")],
    "numeric_bit_unsigned" => [package("numeric_bit_unsigned")],
    "numeric_bit_unsigned-body" => [body("numeric_bit_unsigned")],
    "math_real" => [package("math_real")],
    "math_real-body" => [body("math_real")],
    "math_complex" => [package("math_complex")],
    "math_complex-body" => [body("math_complex")],
    "fixed_float_types" => [package("fixed_float_types")],
    "fixed_generic_pkg" => [package("fixed_generic_pkg")],
    "fixed_generic_pkg-body" => [body("fixed_generic_pkg")],
    "fixed_pkg" => [instance("fixed_pkg")],
    "float_generic_pkg" => [package("float_generic_pkg")],
    "float_generic_pkg-body" => [body("float_generic_pkg")],
    "float_pkg" => [instance("float_pkg")],
];

/// Decodes ISO 8859-1, the VHDL character set: each byte becomes the scalar
/// with the same code. Decoding never fails and is reversed by taking each
/// scalar as a byte.
fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| char::from(b)).collect()
}

/// [`decode_latin1`] of embedded bytes, kept for the life of the process.
/// ASCII decodes to itself, so ASCII bytes are taken as they are, without
/// a copy.
fn decode_latin1_static(bytes: &'static [u8]) -> &'static str {
    match std::str::from_utf8(bytes) {
        Ok(text) if bytes.is_ascii() => text,
        _ => String::leak(decode_latin1(bytes)),
    }
}

/// The vendored IEEE packages in the order of [`IEEE_2008_FILES`], with
/// library `ieee`.
///
/// The files are ISO 8859-1 and embedded as bytes. They are decoded with the
/// same rule as [`load_ieee_2008`] on first use and kept for the life of the
/// process.
pub fn ieee_2008() -> &'static [StdSource] {
    static SOURCES: OnceLock<Vec<StdSource>> = OnceLock::new();
    SOURCES.get_or_init(|| {
        IEEE_2008_FILES
            .iter()
            .zip(IEEE_2008_BYTES)
            .zip(IEEE_2008_UNITS)
            .map(|((&name, bytes), units)| StdSource {
                library: "ieee",
                name,
                path: String::leak(format!("vendor/ieee/{name}.vhdl")),
                text: decode_latin1_static(bytes),
                units,
            })
            .collect()
    })
}

/// Reads the IEEE packages present in `dir`, in the order of
/// [`IEEE_2008_FILES`].
///
/// Missing files are skipped, so the caller can tell from the result which
/// packages are available. Any other I/O error is returned. The bytes are
/// decoded as ISO 8859-1, like [`ieee_2008`]. This function does not verify
/// content. `cargo xtask fetch-ieee` checks each file against
/// `ieee-2008.sha256`.
pub fn load_ieee_2008(dir: &Path) -> io::Result<Vec<OwnedSource>> {
    let mut sources = Vec::new();
    for name in IEEE_2008_FILES {
        let path = dir.join(format!("{name}.vhdl"));
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
        };
        sources.push(OwnedSource {
            library: "ieee",
            name,
            path,
            text: decode_latin1(&bytes),
        });
    }
    Ok(sources)
}

/// 64-bit FNV-1a of the UTF-8 bytes of `text`.
///
/// The value depends only on the text and is the same on every platform and
/// build. It identifies a source revision; it is not a cryptographic hash.
pub fn content_hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_reference_values() {
        assert_eq!(content_hash(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(content_hash("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(content_hash("foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn std_sources_are_ordered_and_distinct() {
        let names: Vec<_> = std_2008().iter().map(|s| s.name).collect();
        assert_eq!(names, ["standard", "textio", "env"]);
        for s in std_2008() {
            assert_eq!(s.library, "std");
            assert!(s.path.ends_with(&format!("{}.vhd", s.name)));
        }
        assert_ne!(
            content_hash(std_2008()[1].text),
            content_hash(std_2008()[2].text)
        );
    }

    #[test]
    fn contexts_are_units_of_library_ieee() {
        for s in ieee_contexts_2008() {
            assert_eq!(s.library, "ieee");
            assert!(s.path.ends_with(&format!("{}.vhd", s.name)));
            assert_eq!(s.units, [context(s.name)]);
        }
    }

    #[test]
    fn vendored_ieee_matches_the_loader() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/ieee");
        let loaded = load_ieee_2008(&dir).unwrap();
        let embedded = ieee_2008();
        assert_eq!(embedded.len(), IEEE_2008_FILES.len());
        assert_eq!(loaded.len(), embedded.len());
        for (e, l) in embedded.iter().zip(&loaded) {
            assert_eq!(
                (e.library, e.name, e.text),
                (l.library, l.name, l.text.as_str())
            );
            assert_eq!(dir.join(format!("{}.vhdl", e.name)), l.path);
            assert!(e.path.ends_with(&format!("/{}.vhdl", e.name)));
        }
        assert!(std::ptr::eq(ieee_2008(), embedded));
    }

    #[test]
    fn embedded_ascii_is_taken_without_a_copy() {
        let ascii: &'static [u8] = b"entity e is end;";
        assert!(std::ptr::eq(decode_latin1_static(ascii).as_bytes(), ascii));
        let latin1: &'static [u8] = b"-- \xa9\n";
        assert_eq!(decode_latin1_static(latin1), decode_latin1(latin1));
        assert_eq!(decode_latin1_static(latin1), "-- \u{a9}\n");
    }

    #[test]
    fn ieee_loader_orders_skips_missing_and_decodes_latin1() {
        let dir = std::env::temp_dir().join(format!("downto-stdlib-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("numeric_std.vhdl"), b"-- \xa9\n").unwrap();
        std::fs::write(dir.join("std_logic_1164.vhdl"), b"package p is end;").unwrap();
        std::fs::write(dir.join("unrelated.vhdl"), b"").unwrap();
        let loaded = load_ieee_2008(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let names: Vec<_> = loaded.iter().map(|s| s.name).collect();
        assert_eq!(names, ["std_logic_1164", "numeric_std"]);
        assert!(loaded.iter().all(|s| s.library == "ieee"));
        assert_eq!(loaded[1].text, "-- \u{a9}\n");
        assert!(load_ieee_2008(&dir).unwrap().is_empty());
    }
}
