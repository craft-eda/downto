# Delivery plan

Start DT0 independently of Craft Lit. Pin the first working runner revision when available. Keep each milestone demonstrable through the library and a minimal CLI. No manifest or dependency manager.

| ID | Deliverable | Exit evidence |
|---|---|---|
| DT0 | Rust workspace, source IDs, spans, diagnostics and lexer | Round-trip a small entity, recover malformed input and print stable token locations |
| DT1 | Lossless parser, unit index, Salsa snapshots and CLI | Parse two units with an error in the first, edit in memory and compare with a fresh parse |
| DT2 | Visibility, declarations and minimal LSP | Navigate a cross-library reference, add a formerly missing package, verify diagnostic removal |
| DT3 | Types, overloads and semantic printers | Resolve function versus index and diagnose distinct nominal types with both declaration sites |
| DT4 | Evaluation, constrained subtypes and sequential IR | A loop-based clog2 computes a 10-bit address for depth 1024, with limit and failure tests |
| DT5 | Binding, hierarchy and generates | Elaborate two identical children with separate identities, change a generic, compare fresh and incremental dumps |
| DT6 | Real IEEE subset and consumer pilot | Compare pinned VHDL fixtures with GHDL and NVC and exercise an independent SiliconCraft adapter |
| DT7 | Broader conformance and performance | Track standards coverage, generative packages, configurations, impure ROM loads and pinned design benchmarks |

Standard library selection: by default, analysis will use the `downto-stdlib` STD sources and the vendored IEEE packages. A host-selected IEEE source directory will be able to replace the vendored packages. A later `--std` CLI option will choose between them. Analysis will not access the network.

## Progress

DT0 landed in #3, #4 and #6. DT1.1 (#10) indexes simple empty entities and recovers after a malformed unit. DT1.2 (#11) adds [per-file Salsa queries](decisions/0002-salsa.md). DT2.1 (#13) adds explicit context clauses and cross-file navigation for empty design units. DT2.2 adds simple integer constants, selected and wildcard imports and initializer navigation across edits. DT2.3 (#16) exposes diagnostics and definition navigation over stdio for open documents.

DT3.1 (#19) adds nominal integer types, scalar subtypes, constrained arrays, basic overload selection and a semantic dump. DT3.2 (#21) adds nested expressions, predefined integer arithmetic, integer conversions and imported overload visibility. Value evaluation remains in DT4.

## First agent issue • DT0.1

Create a stable Rust 2024 library workspace and minimal in-memory source API. Add the fixture `entity e is end entity;` with mixed case, CRLF and a trailing comment. Test exact token-to-source reconstruction, byte offsets and recovery from one invalid token before a second entity. Implement only this lexical slice. Emit an explicit unsupported diagnostic for unimplemented input. No package manager, full parser, filesystem access or dependency on unpublished crates. Run cargo fmt --check, cargo test --workspace and cargo clippy --workspace --all-targets -- -D warnings. Provide failing and passing results. Reviewer tests an edit changing only trivia. DT0.2 adds the CLI printer and first shared fixture.
