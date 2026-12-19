# Downto

An incremental VHDL compiler and elaborator in Rust for SiliconCraft and other consumers.

Downto currently lexes and indexes simple, empty entity declarations. Type checking and elaboration are still planned.

## Try the lexer

Run from the repository root with stable Rust.

```sh
cargo run --quiet -- lex crates/downto/tests/fixtures/entity.vhd
```

`downto lex <file.vhd>` reads one UTF-8 file. Each stdout line contains a half-open byte range and token kind, including whitespace and comments. For example, `0..6 Entity` covers the first six bytes. The lexer continues after unsupported characters and prints diagnostics on stderr. Exit codes are 0 for a clean scan, 1 for lexical diagnostics and 2 for usage or I/O errors.

## Index simple entities

```sh
cargo run --quiet -- parse crates/downto/tests/fixtures/entity.vhd
```

The output `0..25 Entity cpu` identifies the declaration by its half-open byte span and original spelling. The initial grammar accepts `entity NAME is end [entity] [NAME];`. The closing name, when present, must match ignoring ASCII case. Basic names start with an ASCII letter and allow alphanumeric characters separated by single underscores. Only `entity`, `is` and `end` are recognized as reserved words. Other reserved words can still be indexed as names. The lexer preserves VHDL-2008 delimited comments and reports an unfinished comment at EOF. Double-quoted strings and extended identifiers are preserved as single unsupported tokens so that embedded text cannot create declarations. Other design units, context clauses, ports and generics are outside this slice.

After a syntax error the parser looks for the next `entity NAME is` header. It prints complete units in source order and exits with status 1 if any diagnostic was emitted. The library's `parse(Source)` retains source text, tokens, missing-token positions and diagnostics. `Parsed::lookup` returns all matching units in that file, including duplicates. Each parse rebuilds the index.

## Design

- [Founding specification](docs/spec.md)
- [Delivery plan and first issue](docs/plan.md)
- [Agent operating agreement](AGENTS.md)

The owner approves scope. Agents write implementation, tests and documentation. The proposed controls below require separate configuration before autonomous merges.
