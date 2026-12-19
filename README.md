# Downto

An incremental VHDL compiler and elaborator in Rust for SiliconCraft and other consumers.

The first development build recognizes a small subset of tokens in simple entity declarations. Parsing, type checking and elaboration are still planned.

## Try the lexer

Run from the repository root with stable Rust.

```sh
cargo run --quiet -- lex crates/downto/tests/fixtures/entity.vhd
```

`downto lex <file.vhd>` reads one UTF-8 file. Each stdout line contains a half-open byte range and token kind, including whitespace and comments. For example, `0..6 Entity` covers the first six bytes. The lexer continues after unsupported characters and prints diagnostics on stderr. Exit codes are 0 for a clean scan, 1 for lexical diagnostics and 2 for usage or I/O errors.

## Design

- [Founding specification](docs/spec.md)
- [Delivery plan and first issue](docs/plan.md)
- [Agent operating agreement](AGENTS.md)

The owner approves scope. Agents write implementation, tests and documentation. The proposed controls below require separate configuration before autonomous merges.
