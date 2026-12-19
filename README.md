# Downto

An incremental VHDL compiler and elaborator in Rust for SiliconCraft and other consumers.

Downto currently lexes and indexes entities, architectures, packages and package bodies. Type checking and elaboration are still planned.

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

Call `Session::bind` with the source ID and its library. Query a byte in `WIDTH` with `definition_at` to get the declaration span for `Width`. An explicit `use work.sizes.Width;` also links the selected name itself. Only constants declared directly in the package are exported. Earlier declarations in the same unit take precedence over imports.

This slice accepts one name per constant in package declarations and entities, with type spelled `integer` and an unsigned decimal literal or simple name initializer. It does not evaluate expressions, resolve types, analyze transitive package cycles or implement inherited contexts on secondary units. The parse command checks syntax. Binding diagnostics require the library API.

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
