# Downto

An incremental VHDL compiler and elaborator in Rust for SiliconCraft and other consumers.

Downto currently lexes and indexes entities, architectures, packages and package bodies. It checks a first subset of typed constant initializers. Elaboration is still planned.

## Try the lexer

Run from the repository root with stable Rust.

```sh
cargo run --quiet -- lex crates/downto/tests/fixtures/entity.vhd
```

`downto lex <file.vhd>` reads one UTF-8 file. Each stdout line contains a half-open byte range and token kind, including whitespace and comments. For example, `0..6 Entity` covers the first six bytes. The lexer continues after unsupported characters and prints diagnostics on stderr. Exit codes are 0 for a clean scan, 1 for lexical diagnostics and 2 for usage or I/O errors.

## Index design units

```sh
cargo run --quiet -- parse crates/downto/tests/fixtures/entity.vhd
```

The output `0..25 Entity cpu` identifies the declaration by its half-open byte span and original spelling. The initial grammar accepts `entity NAME is end [entity] [NAME];`. The closing name, when present, must match ignoring ASCII case. Basic names start with an ASCII letter and allow alphanumeric characters separated by single underscores. Only the keywords in the supported grammar are reserved. Other reserved words can still be indexed as names. The lexer preserves VHDL-2008 delimited comments and reports an unfinished comment at EOF. Double-quoted strings and extended identifiers are preserved as single unsupported tokens so that embedded text cannot create declarations. The parser also accepts empty architectures, packages and package bodies, library lists and individual `use library_name.package_name.all;` clauses. Ports, generics, subprograms and architecture statements are outside this slice.

After a syntax error the parser looks for the next context clause or supported unit header. It prints complete units in source order and exits with status 1 if any diagnostic was emitted. The library's `parse(Source)` retains source text, tokens, missing-token positions and diagnostics. `Parsed::lookup` returns all matching units in that file, including duplicates. Each parse rebuilds the index.

## Edit sources in memory

The library's `Session` caches analysis per source ID. The host assigns stable IDs and supplies UTF-8 text. Unknown IDs return `None`.

```rust
use downto::{Session, SourceId};

let mut session = Session::default();
let id = SourceId(1);
session.set_source(id, "entity cpu is end");
let before = session.analyze(id).unwrap();
session.set_source(id, "entity cpu is end;");
let after = session.analyze(id).unwrap();
assert!(!before.diagnostics().is_empty());
assert_eq!(after.lookup("CPU").count(), 1);
```

An edit triggers a full parse of that file on its next query. Identical edits and changes to unrelated files reuse the cached result. Retaining an `Arc<Analysis>` keeps its source text and syntax tables alive across edits or session drop. Each snapshot covers one file. Incremental reparsing inside a file, source removal and persistent storage are outside this milestone.

## Navigate across files

The host supplies the complete set of sources and logical libraries for each binding request. In this example the importing unit precedes the package declaration.

```rust
use downto::{Session, SourceId};

let mut session = Session::default();
let top = SourceId(1);
let pkg = SourceId(2);
let text = "library util; use util.words.all; entity cpu is end;";
session.set_source(top, text);
session.set_source(pkg, "package Words is end package;");
let links = session.bind(&[(top, "rtl"), (pkg, "util")]).unwrap();
assert!(links.diagnostics.is_empty());
let span = links.definition_at(top, text.find("words").unwrap()).unwrap();
assert_eq!(&links.text(span.source).unwrap()[span.range.clone()], "Words");
```

Navigation covers package imports, the entity in an architecture header and the primary package for a body. Byte offsets refer to the text retained by the returned snapshot. Calling `bind` again reuses per-file analysis and rebuilds the cross-file index. Use the same API for integer constants.

## Navigate integer constants

```vhdl
package sizes is
  constant Width : integer := 1_024;
end package;
use work.sizes.all;
entity chip is
  constant BusWidth : integer := WIDTH;
end entity;
```

Call `Session::bind` with the source ID and its library. Query a byte in `WIDTH` with `definition_at` to get the declaration span for `Width`. An explicit `use work.sizes.Width;` also links the selected name itself. Imports expose types, subtypes, functions and constants declared directly in the package. A local function hides imported functions with the same parameter and result base types. Other imported overloads remain visible.

The parse command checks syntax. Use the binding API, language server or check command for semantic diagnostics.

## Check types

Run `cargo run --quiet -- check crates/downto/tests/fixtures/nominal.vhd` to see an intentional error. The file declares Bytes and Bits with the same bounds. Downto reports both declarations and exits with status 1. The dump lists initializer byte ranges, decisions and expected base types. The number after @ is the declaration offset in that file.

```vhdl
package choices is
  type T is range -1 to 5;
  type Vec is array (3 downto 0) of T;
  function f return Vec;
  function f(x : integer) return integer;
  constant a : T := f(1);
  constant b : integer := f(1);
end;
```

The first initializer indexes the result of the parameterless function. The second calls the unary function. In Rust, inspect `Bindings::expressions` for expected types, decisions and rejected candidates. See the [implementation boundary](docs/spec.md#dt32-implementation-boundary) for the supported syntax. The CLI checks a single file in work. The library and language server also resolve cross-file references.

## Inspect nested expressions

Run `cargo run --quiet -- check crates/downto/tests/fixtures/expressions.vhd`. The [fixture](crates/downto/tests/fixtures/expressions.vhd) has two functions called read_word. In `widen(read_word(1) + 2 * 3)`, the parameter of widen selects the overload returning Word. The next two initializers explicitly convert between Word and integer. The command reports Call, Conversion and Arithmetic. It does not evaluate the values.

For a uniquely resolved expression, each entry in `Expression::decisions` corresponds to the same index in `Initializer::nodes`. The root is last. A missing decision base denotes a universal integer. Use `Bindings::definition_at` on nested names to navigate to the selected declarations.

## VHDL corpus

[crates/downto/tests/corpus](crates/downto/tests/corpus) holds original VHDL-2008 designs that every pipeline stage is tested against. [manifest.txt](crates/downto/tests/corpus/manifest.txt) lists each design's sources in analysis order with their logical libraries and the units to elaborate, optionally with generic overrides. A design that only one reference tool accepts names that tool, with the reason in a comment. `cargo test --test corpus` checks the manifest and runs each stage's per-design assertions. Other integration tests load the manifest through `tests/common/corpus.rs`.

Every design must analyse and elaborate with the pinned reference tools. CI does not install them. Run the check locally with Nix.

```sh
nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} -c tools/corpus.sh
```

The script prints one PASS, FAIL or SKIP line per tool and step. It exits non-zero on any failure, a malformed manifest, an unknown design name or a tool version other than the pinned one. Set `ALLOW_UNPINNED=1` to run other versions. Pass design names to check a subset. Set `TOOLS=nvc` to use one tool.

## Design

- [Founding specification](docs/spec.md)
- [Delivery plan and first issue](docs/plan.md)
- [Agent operating agreement](AGENTS.md)

The owner approves scope. Agents write implementation, tests and documentation. The proposed controls below require separate configuration before autonomous merges.

## Use the language server

Configure your editor to launch `downto lsp` over stdio. Open both the consumer and the file that declares the package. Downto publishes diagnostics for all open documents and supports go-to-definition on unit references, selected imports and simple constant references. Edits use full document synchronization.

All buffers default to logical library `work`. For a cross-library example, pass the following client settings when initializing the server.

```json
{"initializationOptions":{"libraries":{"file:///rtl/defs.vhd":"util"}}}
```

Open `file:///rtl/defs.vhd` with `package defs is constant Width : integer := 8; end;`. In a second buffer enter `library util; use util.defs.all; package consumer is constant N : integer := Width; end;`. Jump from `Width` to its declaration. Rename it in the first buffer to see the unresolved reference in the second. Closing a document removes it from analysis. The server never scans the filesystem.
