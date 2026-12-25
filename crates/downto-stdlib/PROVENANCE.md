# Provenance

## STD sources and IEEE contexts

The files under `std/2008/` were written for the downto project. They follow the declarations that IEEE Std 1076-2008 specifies for the predefined packages. No text was copied from another tool's library sources. They are covered by the licence of the downto repository.

| File | Package | LRM clause |
|---|---|---|
| `std/2008/standard.vhd` | STD.STANDARD | 16.3 |
| `std/2008/textio.vhd` | STD.TEXTIO | 16.4 |
| `std/2008/env.vhd` | STD.ENV | 16.5 |

The context declarations of library IEEE are written for the project too, because the upstream of the IEEE packages publishes none.

| File | Context declaration | LRM clause |
|---|---|---|
| `ieee/2008/ieee_bit_context.vhd` | IEEE.IEEE_BIT_CONTEXT | 16.9 |
| `ieee/2008/ieee_std_context.vhd` | IEEE.IEEE_STD_CONTEXT | 16.9 |

The files are UTF-8. Each scalar denotes the ISO 8859-1 character with the same code, which is how the downto lexer reads them. The CHARACTER enumeration in `standard.vhd` therefore uses U+00A0 to U+00FF for positions 160 to 255.

Implementation-defined choices for the 2008 profile:

- INTEGER is `-2147483648 to 2147483647`.
- REAL is IEEE 754 binary64, bounded by `±1.7976931348623157e308`.
- TIME counts femtoseconds in 64 bits. The lower bound is written `-9223372036854775807 - 1`. The literal 9223372036854775808 does not fit a 64-bit universal integer in some tools.
- NOW is declared `impure`, as in the 2008 listing in clause 16.3. Across editions NOW was pure in 1987, impure in 1993 and 2000, pure in 2002, and impure in 2008 and 2019. NVC 1.23.1 agrees for 2008. It rejects `package body p is pure function f return delay_length is begin return now; end function; end package body;` with `pure function F cannot call impure function NOW`. GHDL 6.1.0 does not check the purity of calls to NOW in any edition, so it is no evidence either way. A profile for another edition gets its own file.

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

The IEEE packages are vendored unmodified under the Apache License 2.0 in `vendor/ieee`. That directory holds the upstream LICENSE and AUTHORS.md, a NOTICE, and its own PROVENANCE.md with the upstream commit and per-file SHA-256. They are the upstream 1076-2019 tag, commit 16a012320947d378611cc7457f64ed76cb52bac4, used with the 2008 profile because upstream publishes no 2008 edition. All 22 files analyse without errors or warnings under NVC 1.23.1 with `nvc --std=2008 --work=ieee:<scratch dir> -a <file>`, in manifest order. Because the work library is named `ieee`, their `library ieee` references resolve to the files being analysed, not to NVC's bundled IEEE library. The manifest keeps the name `ieee-2008.sha256` because it serves the 2008 profile. `cargo xtask fetch-ieee` fetches the same commit, and `--check-vendored` compares the result with the vendored copy.
