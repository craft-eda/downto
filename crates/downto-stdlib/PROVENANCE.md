# Provenance

## STD sources

The files under `std/2008/` were written for the downto project. They follow the declarations that IEEE Std 1076-2008 specifies for the predefined packages. No text was copied from another tool's library sources. They are covered by the licence of the downto repository.

| File | Package | LRM clause |
|---|---|---|
| `std/2008/standard.vhd` | STD.STANDARD | 16.3 |
| `std/2008/textio.vhd` | STD.TEXTIO | 16.4 |
| `std/2008/env.vhd` | STD.ENV | 16.5 |

The files are UTF-8. Each scalar denotes the ISO 8859-1 character with the same code, which is how the downto lexer reads them. The CHARACTER enumeration in `standard.vhd` therefore uses U+00A0 to U+00FF for positions 160 to 255.

Implementation-defined choices for the 2008 profile:

- INTEGER is `-2147483648 to 2147483647`.
- REAL is IEEE 754 binary64, bounded by `±1.7976931348623157e308`.
- TIME counts femtoseconds in 64 bits. The lower bound is written `-9223372036854775807 - 1`. The literal 9223372036854775808 does not fit a 64-bit universal integer in some tools.
- NOW is declared `impure`. This matches the 1076-2019 listing and NVC. GHDL accepts calls from pure functions.

Implicitly declared operations are not written out. Each file lists them in its header. The universal types and their operators are built into the analyser.

## Intrinsic convention

Every subprogram declared in these packages has no VHDL implementation. Each one is decorated with the predefined FOREIGN attribute in the declarative part where it is declared:

```vhdl
attribute FOREIGN of READ [LINE, BIT, BOOLEAN] : procedure is
  "downto:intrinsic std.textio.read [line, bit, boolean]";
```

The value is `downto:intrinsic `, followed by the lower-case library, package and designator separated by dots, a space and the signature from the attribute specification in lower case. The value is unique for each overload. A later stage binds a subprogram to an intrinsic only if its declaration has such a value and the file's content hash is in the trusted set.

TEXTIO and ENV have package bodies so that each design file is complete. Each body reports `intrinsic not bound` with severity FAILURE. STANDARD has no body. NOW is decorated after the declaration of FOREIGN.

The LRM defines the value of FOREIGN as implementation-defined. GHDL 6.1.0 rejects any value that does not begin with `VHPIDIRECT`. NVC 1.23.1 accepts these values.

## Content hash

`downto_stdlib::content_hash` is 64-bit FNV-1a over the UTF-8 bytes of a source. It identifies a revision of these files. It is not a cryptographic hash.

## IEEE sources

No IEEE source is included in this crate. `tools/fetch-ieee.sh` downloads them from https://opensource.ieee.org/vasg/Packages at the commit pinned in `ieee-2008.sha256`. It checks every file against the SHA-256 recorded there. Upstream publishes them under the Apache License 2.0. The script places that licence next to the files. Whether to vendor them is an owner decision.

That repository publishes one edition, tagged `1076-2019`. The pinned commit is that tag. Its changelog records only licence header changes after the initial upload, and it has no 1076-2008 tag. NVC 1.23.1 analyses all 22 files in VHDL-2008 mode. GHDL 6.1.0 ships a modified copy as its own VHDL-2008 IEEE library.
