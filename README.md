# Downto

An incremental VHDL compiler and elaborator in Rust for SiliconCraft and other consumers.

Downto lexes and parses VHDL-2008 into a lossless syntax tree, indexes design units and checks a first subset of typed constant initializers. Statement parsing and elaboration are planned.

## Try the lexer

Run from the repository root with stable Rust.

```sh
cargo run --quiet -- lex crates/downto/tests/fixtures/entity.vhd
```

`downto lex <file.vhd>` reads one file, as UTF-8 when it is valid UTF-8 and otherwise as ISO 8859-1 (every byte one character); ranges count bytes of the UTF-8 text, so a Latin-1 letter above 0x7F spans two. All commands read sources this way. Each stdout line contains a half-open byte range and token kind, including whitespace and comments. Other tokens also show their spelling, with control characters escaped. For example, `0..6 Entity EnTiTy` covers the first six bytes. Exit codes are 0 for a clean scan, 1 for lexical diagnostics and 2 for usage or I/O errors.

The lexer covers the VHDL-2008 lexical grammar: all 115 reserved words, basic and extended identifiers, decimal and based literals, character, string and bit string literals, every delimiter including `?=`, `??`, `<<` and `>>`, comments and tool directives. An apostrophe after a name, `)`, `]`, `all` or the `subtype` attribute is a tick. Elsewhere `'c'` is a character literal, so `t'('1')`, `x'subtype'('0')` and `x'range` all lex as written. Each malformed token keeps its intended kind and receives a diagnostic with a stable code (DT0001 to DT0019) on stderr. Lexing then continues. The [lexical boundary](docs/spec.md#dt03-lexical-boundary) lists the rules. Craft Lit fixtures for every token category live in [crates/downto/tests/lit/lex](crates/downto/tests/lit/lex).

## Inspect the syntax tree

```sh
cargo run --quiet -- tree crates/downto/tests/fixtures/entity.vhd
```

`downto tree <file.vhd>` parses one file into a lossless concrete syntax tree and prints it with one line per node or token, indented by depth. Each node shows its kind and half-open byte range. Each token shows its kind, range and spelling. Whitespace and comments are omitted from the dump but kept in the tree, so the tree reprints the file exactly. For `package p is constant c : integer := a + b * c ** d; end;` the dump nests `c ** d` inside `b * ...` inside `a + ...`:

```text
BinaryExpr@37..51
  SimpleName@37..38
    Identifier@37..38 a
  Plus@39..40 +
  BinaryExpr@41..51
    SimpleName@41..42
      Identifier@41..42 b
    Star@43..44 *
    BinaryExpr@45..51
```

The grammar covers VHDL-2008 design units, context clauses, all declarations, the complete name and expression grammar, all sequential and concurrent statements, generates and configuration declarations. `f(x)` stays one Application node until types decide between a call, an index, a slice or a conversion. `label : name ;` is an AmbiguousInstantiationOrCall node, since it may be a component instantiation or a procedure call. PSL directives, declarations and verification units are kept as tokens. Absent tokens print as `missing` and unparsable tokens sit in Error nodes. Diagnostics go to stderr with stable codes (DT0100 to DT0109), and the exit status is 1 when any error is emitted. The [syntax boundary](docs/spec.md#dt04-syntax-boundary) lists the rules. In Rust, `parse(Source).tree` is the root `SyntaxNode`, and `downto::syntax::ast` offers typed accessors.

## Index design units

```sh
cargo run --quiet -- parse crates/downto/tests/fixtures/entity.vhd
```

The output `0..25 Entity cpu` identifies a design unit by its half-open byte span and original spelling. Architectures, configurations and package instantiations also name their target, as in `Architecture rtl of work.cpu`. Entities, architectures, packages, package bodies, package instantiations, configurations and context declarations are listed. A unit is listed when its name is well formed and its final semicolon is present, even if its body or closing name contains errors. Reserved words such as `signal` or `units` cannot name units. String literals, extended identifiers and comments are single tokens, so embedded text cannot create declarations.

The command exits with status 1 if any diagnostic was emitted. The library's `parse(Source)` retains source text, tokens, missing-token positions, the tree and diagnostics. `Parsed::lookup` returns all matching entities in that file, including duplicates. Each parse rebuilds the index.

## List units across libraries

```sh
cargo run --quiet -- units \
  ctx_lib=crates/downto/tests/corpus/context_lib/ctx_packages.vhd \
  ctx_lib=crates/downto/tests/corpus/context_lib/contexts.vhd \
  crates/downto/tests/corpus/context_lib/panel.vhd
```

`downto units [--std=bundled|none] [--list-bundled] [--assume-lib LIB]... [--strict] [--] [LIB=]PATH...` indexes the design units of several files at once, against the bundled STD and IEEE libraries. Each path may carry a logical library, `work` by default. After `--` every argument is a path. A file named again for the same library, under any spelling of its path, is read once. Library and unit names are printed folded to lower case. Output is sorted by library and unit name, so it does not depend on the order of the arguments:

```text
bundled ieee.numeric_std
bundled ieee.std_logic_1164
bundled std.standard
bundled std.textio
...
work.debouncer entity crates/downto/tests/corpus/context_lib/panel.vhd:45..268
  deps ctx_lib.board_ctx
  arch rtl crates/downto/tests/corpus/context_lib/panel.vhd:270..984
    deps work.debouncer
```

Each primary unit line gives the library, name, kind and byte range; configurations and package instantiations also name their entity or uninstantiated package (`configuration of work.top`). `deps` lists the units the unit depends on: units named by its context clause, including context declarations, its entity or package, and entities and configurations named by configurations, entity aspects and direct instantiations. Architectures named in entity aspects and direct instantiations are bound at elaboration and impose no analysis order: `binds` lists those that exist and `unresolved` those that do not. Architectures and package bodies follow their primary unit; a secondary unit whose primary unit is absent appears under `LIB.NAME missing`. Then come `external` lines and one `order` line per unit, an analysis order in which every unit follows its dependencies.

Missing units, duplicates, wrong unit kinds, invisible libraries, context reference cycles and dependency cycles are reported on stderr with codes DT0200 to DT0212, as listed in the [unit index boundary](docs/spec.md#dt20-unit-index-boundary); errors make the exit status 1. STD and the IEEE packages are bundled: each `bundled` line at the top names one the design reaches, so `use ieee.std_logic_1146.all` is a missing unit (DT0202). `--list-bundled` prints the bundled units in full under virtual paths such as `<ieee>/numeric_std.vhdl`, and `--std=none` leaves them out, for hosts that supply STD and IEEE themselves. A file of yours in library `ieee` or `std` joins the bundled units, and one that repeats a bundled unit's name is a duplicate (DT0201). Every unit except a context declaration implicitly depends on STD.STANDARD; the dump leaves that edge out. `--assume-lib NAME` declares another library external (naming `std` or `ieee` is an error unless `--std=none`): units missing from it are listed as `external` dependencies instead of diagnosed.

In Rust, `downto::api::Session` holds files and libraries and recomputes only what an edit affects. `Session::units` returns an immutable `IndexReport` that stays valid after edits; `downto::dump::units` prints it. Adding a missing package repairs earlier misses without reanalysing unrelated files, and an edit inside a unit body leaves the unit maps and lookups untouched.

## Lower units to HIR

```sh
cargo run --quiet -- hir --bodies --unit work.debouncer \
  ctx_lib=crates/downto/tests/corpus/context_lib/ctx_packages.vhd \
  ctx_lib=crates/downto/tests/corpus/context_lib/contexts.vhd \
  crates/downto/tests/corpus/context_lib/panel.vhd
```

`downto hir [--unit LIB.NAME] [--bodies] [--digest] [--strict] [--] [LIB=]PATH...` lowers every indexed design unit to its HIR and prints it, sorted by library and unit name. `--unit` keeps the units of one library and primary name, secondary units included. Paths, `--` and source decoding work as for `downto units`. Each unit lists its item tree: numbered entries for its library and use clauses, interface lists, statement labels and declarations, each with its declaration expressions as s-expressions, and the regions of labelled processes, blocks, generates and configurations. `implicit T` marks where the predefined operations of type `T` are declared. Bracketed notes show further item-tree facts: `[mark P]` is the type mark path of an interface object or a function result, `[mapped]` a generic map in a package or subprogram header, `[signature P, Q return R]` the marks of an alias or instantiation signature, `[name k of n]` a name's position in an identifier list, and `[k of if-generate G]` a generate alternative's statement. `--digest` adds a hash of each unit's lowered form, equal for units with equal text wherever they sit. `--bodies` adds the concurrent body of each entity and architecture and the bodies of processes and subprograms:

```text
work.debouncer(rtl) architecture crates/downto/tests/corpus/context_lib/panel.vhd
  0 label filter process
  1 use ctx_lib.units_pkg.cycles_for
  2 constant hold : (subtype natural) := (apply cycles_for clk_freq settle)
  ...
  body process filter
    sensitivity clk
    if
      when (apply rising_edge clk)
        signal-assign sync <= [(& raw (apply sync 0))]
```

Names are not resolved: `(apply f x)` stands for a call, an index, a slice or a conversion alike. Literals are decoded, so `16#FF#` prints as `255` and `12SX"F-"` as `b"11111111----"`. Lexical, syntax and lowering diagnostics go to stderr, and errors make the exit status 1; the lowering codes are listed in the [HIR boundary](docs/spec.md#dt05-hir-boundary).

In Rust, `Session::hir` returns a `HirReport` with each unit's item tree, declaration expressions, bodies and source maps; `downto::dump::hir` prints it. The item tree holds no expressions or offsets, so an edit inside a body or an initial value leaves it equal and queries that read only the item tree do not rerun.

## Resolve names

```sh
cargo run --quiet -- bind --unit work.debouncer \
  ctx_lib=crates/downto/tests/corpus/context_lib/ctx_packages.vhd \
  ctx_lib=crates/downto/tests/corpus/context_lib/contexts.vhd \
  crates/downto/tests/corpus/context_lib/panel.vhd
```

`downto bind [--std=bundled|none] [--unit LIB.NAME] [--candidates] [--strict] [--] [LIB=]PATH...` resolves every name of every unit and prints one line per name use, in source order, with the byte range and what the name denotes:

```text
work.debouncer(rtl) architecture crates/downto/tests/corpus/context_lib/panel.vhd
  290..299 debouncer -> work.debouncer@entity
  317..326 units_pkg -> ctx_lib.units_pkg@package
  369..379 cycles_for -> ctx_lib.units_pkg.cycles_for@function
  380..388 clk_freq -> work.debouncer.clk_freq@generic
  493..497 hold -> work.debouncer(rtl).hold@constant
  536..539 '0' -> overloaded(3)
  679..690 rising_edge -> overloaded(3)
```

A declaration prints as its library, unit, enclosing labels and name, with its kind after `@`. Names that may denote several overloaded declarations print `overloaded(n)`; `--candidates` lists them, and the type stage chooses between them. Record elements and protected methods selected from objects print `deferred(field)`, formals of subprogram calls `formal`, and predefined attributes `predefined-attribute`. Paths, `--unit` and `--std` work as for `downto hir` and `downto units`. Diagnostics such as undeclared names (DT0206), conflicting use clauses (DT0207) and duplicate declarations (DT0208) go to stderr, and errors make the exit status 1; the codes are listed in the [name resolution boundary](docs/spec.md#name-resolution-boundary).

In Rust, `Session::resolve` returns a `BindReport` with every use and its resolution, `Session::resolution_at` the use at a byte offset and `Session::declaration_at` the defining name it denotes; `downto::dump::bind` prints a report. Resolution reads other units only through their item trees, so editing a body or an initial value re-resolves only that unit or body.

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

The checker works on entity and package declarations within the [implementation boundary](docs/spec.md#dt31-implementation-boundary). Valid syntax outside that subset, such as ports, signals, architecture declarations or multi-argument calls, is reported with DT0307 rather than ignored: one diagnostic per design unit, at the first such construct, stating how many constructs in the unit are outside the subset. Declarations with syntax errors are skipped because the parse already reported them.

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

## Standard library sources

The `downto-stdlib` crate supplies VHDL-2008 standard library source text. It does not analyse that text. `downto_stdlib::std_2008()` returns STD.STANDARD, STD.TEXTIO and STD.ENV in analysis order. The project wrote these packages from IEEE 1076-2008 clauses 16.3 to 16.5. Implicit operations are not written out. Each subprogram carries a `FOREIGN` value of the form `"downto:intrinsic std.textio.read [line, bit, boolean]"`, which marks it for an intrinsic implementation. [PROVENANCE.md](crates/downto-stdlib/PROVENANCE.md) records the clauses and conventions.

`downto_stdlib::ieee_2008()` returns the IEEE packages, such as std_logic_1164, numeric_std, math_real and the fixed and float packages, in analysis order with library `ieee`. They are vendored unmodified in [crates/downto-stdlib/vendor/ieee](crates/downto-stdlib/vendor/ieee) under the Apache License 2.0. That directory holds the upstream LICENSE, a [NOTICE](crates/downto-stdlib/vendor/ieee/NOTICE) and a [PROVENANCE](crates/downto-stdlib/vendor/ieee/PROVENANCE.md) table with per-file SHA-256. They are the upstream 1076-2019 tag of https://opensource.ieee.org/vasg/Packages, used with the 2008 profile because upstream publishes no 2008 edition. `cargo test` lexes and parses every vendored file and checks its bytes against [ieee-2008.sha256](crates/downto-stdlib/ieee-2008.sha256). `downto_stdlib::load_ieee_2008(dir)` reads a host-supplied copy with the same order and decoding.

`downto_stdlib::ieee_contexts_2008()` returns the context declarations `ieee.ieee_bit_context` and `ieee.ieee_std_context`, which the project wrote from clause 16.9.

To verify the vendored copy against upstream, or to fetch a copy elsewhere:

```sh
cargo xtask fetch-ieee --check-vendored   # fetch the pinned commit and compare with vendor/ieee
cargo xtask fetch-ieee                    # fetch and verify into target/ieee-2008
```

`fetch-ieee` downloads with `curl`, checks every file's SHA-256 and prints the upstream licence. On any mismatch it fails without changing the destination. To move to another upstream revision, update the commit and hashes in the manifest, fetch, copy the files into `vendor/ieee`, and update its PROVENANCE.md and NOTICE.

## Run the lit suites

Each stage has a directory of fixtures under `crates/downto/tests/lit/<stage>/`, matching the CLI subcommands `lex`, `parse`, `tree`, `check`, `units` and `hir`. A fixture may hold several files, each starting at a `-- FILE: name.vhd` line; they are staged next to `input.vhd` and can be passed to the command by name, as in `-- RUN: downto units util=pkg.vhd top.vhd | FileCheck %s`. A fixture is a VHDL file whose comments hold one `RUN` line, such as `-- RUN: not downto check %s 2>&1 | FileCheck %s`, and the `CHECK` lines for the output. [Craft Lit](https://github.com/craft-eda/craft-lit) runs every fixture against the built binary. Diagnostics name the file `input.vhd`.

```sh
cargo test --test suite lit::          # all stages
cargo test --test suite lit::parse     # one stage
```

Each stage is a separate test of the `lit` module of the test suite. It discovers fixtures recursively in sorted order, runs them on a worker pool, reports every failing fixture in that order and fails when its directory holds none. A new stage adds a directory and its name to the `stages!` list in `crates/downto/tests/lit.rs`.

## VHDL corpus

[crates/downto/tests/corpus](crates/downto/tests/corpus) holds original VHDL-2008 designs that every pipeline stage is tested against. [manifest.txt](crates/downto/tests/corpus/manifest.txt) lists each design's sources in analysis order with their logical libraries and the units to elaborate, optionally with generic overrides. A `run` line marks a self-checking testbench, which is also simulated; the design's `pass` line gives the text its runs print on success, or `-` for testbenches that print none. A design that only one reference tool accepts names that tool, with the reason in a comment. A `norun` line exempts one tool from simulating the design, or with `run:N` only its Nth run line, with the reason. `cargo test --test suite corpus::` checks the manifest and runs each stage's per-design assertions. Other integration tests and `cargo xtask corpus` load the manifest through the internal `downto-testdata` crate.

Every design must analyse and elaborate with the pinned reference tools, and every testbench on a `run` line must pass in them and end by calling `std.env.finish` or `std.env.stop`. CI does not install them. Run the check locally with Nix.

```sh
nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} -c cargo xtask corpus
```

The command prints one PASS, FAIL or SKIP line per tool and step, then the totals. Each run has its own scratch directory under `target/`, since some testbenches write files. Both tools run with a stop time of 60 s of simulated time. A run passes only if the tool exits with status 0, its output shows that the testbench called `std.env.finish` or `std.env.stop` at or before the stop time, and the pass line is printed. NVC shows the call with a `FINISH called` or `STOP called` note, optionally ending `with status 0`, followed by a `Procedure FINISH [` or `Procedure STOP [` line located in its std.env body (`lib/std.08/env-body.vhd:N`), which a one-line `report` of the same text and a user procedure of the same name lack; GHDL shows it with a `simulation finished @TIME` or `simulation stopped @TIME` line, optionally ending `with status 0`, and since GHDL 6.1.0 can run past the stop time (a `wait for 70 sec` from time 0 finishes at 70 s, while the same wait after `wait for 5 ns` stops at the stop time), that TIME must not exceed the stop time. So a run fails on a non-zero exit status (an assertion of severity error or failure), a crash, the wall-clock limit (`TIMEOUT`, 120 seconds by default), reaching the stop time, finishing after it, ending without calling `std.env.finish` or `std.env.stop` (for example by running out of events), or a missing pass line. GHDL reports reaching its stop time; NVC 1.23.1 ends there silently, so the missing finish catches it. A testbench that never ends thus fails at the stop time if its events are sparse, and at the wall-clock limit if they are dense. The reports are matched as text, so any testbench output that reproduces a tool's finish lines, written with textio or as a report whose text carries a line break, is taken for a finish. The command exits non-zero on any failure, a malformed manifest, an unknown design name or a tool version other than the pinned one. Set `ALLOW_UNPINNED=1` to run other versions. Pass design names to check a subset. Set `TOOLS=nvc` to use one tool. `cargo xtask corpus --self-test` runs the check against fake tools; `cargo test` runs it too.

## Reject corpus

[crates/downto/tests/reject](crates/downto/tests/reject) holds small designs with one seeded semantic defect each. [classes.txt](crates/downto/tests/reject/classes.txt) lists the defect classes and the stage that must diagnose each one. [manifest.txt](crates/downto/tests/reject/manifest.txt) records each case's files, the defect line, how each reference tool rejects it and an optional fixed twin. `cargo test --test suite reject::` checks the manifests and that every case parses and reprints cleanly. Stage tests and `cargo xtask reject` load the cases through the internal `downto-testdata` crate.

```sh
nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} -c cargo xtask reject
```

The command fails if either tool accepts a case, crashes, rejects it at another phase or with a message that does not match the recorded one, or rejects a twin.
- `cargo xtask reject --disputed` checks that each tool still does what `disputed.txt` records for the cases on which the tools disagree.
- `cargo xtask reject --self-test` runs the check against fake tools; `cargo test` runs it too.
- `LOGS=DIR cargo xtask reject` keeps the tool logs, and `cargo xtask reject-record MANIFEST DIR` records seeded lines and expected messages from them, for review.

## Repository tooling

All repository tooling is Rust, in the `xtask` crate; the repository holds no Python or shell scripts, and a test enforces that. `cargo xtask --help` lists the commands:

- `cargo xtask report` checks [docs/examples.tsv](docs/examples.tsv) against the specification and the test list and prints the requirement-to-example table; CI appends it to the job summary. An entry names a test by its full name or, when one test alone has it, by the last part of its name. It also checks the clause coverage table [docs/clauses.tsv](docs/clauses.tsv) and prints the number of its rows per status.
- `cargo xtask test-time [--budget SECONDS] [--log PATH|-]` runs `cargo test --workspace --locked`, or reads the output of an earlier run such as a CI log, and prints the build time and the seconds of each test binary, slowest first. It fails when a binary fails or the binaries take longer than the budget together, 240 s by default (see [docs/plan.md](docs/plan.md)).
- `cargo xtask corpus`, `cargo xtask reject` and `cargo xtask fetch-ieee` are described above.
- `cargo xtask bind-crosscheck [FIXTURE ...]` analyses the `bind` lit fixtures with NVC and GHDL and lists the fixtures where a tool's verdict differs from the fixture's.
- `cargo xtask bench [--runs N] [--json PATH] [STAGE ...]` builds xtask in release mode and measures each stage (lex, parse, units, hir, bind, types, eval, elab, which elaborates every top of the corpus manifest, and design, which lowers the same tops) over the bundled STD and IEEE sources, analysed as host files, and over the positive corpus, one session per design. Each row runs its stage and every earlier one, as a host asking for that stage's result would, so the times are cumulative. Every sample runs in a fresh child process on one thread; the table gives files, lines, the minimum, median and maximum wall time over N runs (5 by default), lines per second at the median, the largest peak resident memory of the runs and the diagnostic count, which is 0 for every row but design, whose warnings name what a design lacks. Peak memory comes from `/proc/self/status` on Linux and `/usr/bin/time -l` on macOS, and is not reported elsewhere; on macOS the command stops with an error if `/usr/bin/time` is missing. On macOS a second table gives the median of the instructions each sample retired, which does not depend on the load of the machine; the difference between two rows is the work of the later stages. The corpus rows count only the designs' own lines, while their times include the work each session does on the bundled STD and IEEE libraries that the designs use, so their lines per second understate the speed on design code alone. The command then loads the whole corpus, analyses every design to eval, and re-analyses with no edit, after adding a word to the first comment of the largest corpus file that has a statement sequence, and after inserting `null;` at the start of that sequence; it reports the time for all designs, the time for the edited design alone and the number of query executions. Only the queries that record their executions are counted, so the count is a lower bound. `--json PATH` also writes the results, with every sample, its instructions where known and the executions per query, to PATH; nothing is written otherwise. Stage names restrict the run, and `incremental` selects the edit measurement. The command compares nothing with a threshold. `cargo xtask bench --self-test` measures a fake stage that holds 64 MiB and checks the shape of the table and the JSON; `cargo test` runs it too.

Commands that run NVC or GHDL expect them on `PATH` at the pinned versions, NVC 1.23.1 and GHDL 6.1.0, as provided by `nix shell github:NixOS/nixpkgs/f13cc2263db2091fb4650f8029eb334455cbde33#{nvc,ghdl} -c cargo xtask <command>`.

## Design

- [Founding specification](docs/spec.md)
- [Delivery plan](docs/plan.md)
- [Agent operating agreement](AGENTS.md)

The owner approves scope. Agents write implementation, tests and documentation. The proposed controls below require separate configuration before autonomous merges.

## Use the language server

Configure your editor to launch `downto lsp` over stdio. Open both the consumer and the file that declares the package. Downto publishes diagnostics for all open documents and supports go-to-definition on unit references, selected imports and simple constant references. Edits use full document synchronization.

All buffers default to logical library `work`. For a cross-library example, pass the following client settings when initializing the server.

```json
{"initializationOptions":{"libraries":{"file:///rtl/defs.vhd":"util"}}}
```

Open `file:///rtl/defs.vhd` with `package defs is constant Width : integer := 8; end;`. In a second buffer enter `library util; use util.defs.all; package consumer is constant N : integer := Width; end;`. Jump from `Width` to its declaration. Rename it in the first buffer to see the unresolved reference in the second. Closing a document removes it from analysis. The server never scans the filesystem.

## Licence

downto is licensed under the [Apache License 2.0](LICENSE). The vendored IEEE packages carry their own Apache-2.0 notices in [crates/downto-stdlib/vendor/ieee](crates/downto-stdlib/vendor/ieee).
