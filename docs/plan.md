# Delivery plan

Downto grows as a pipeline of stages. Each stage has a printer, a CLI action and its own test suite. A stage is complete when its suite passes and the whole corpus passes through it without an unexpected diagnostic. No manifest or dependency manager.

## Stages

| Stage | CLI action | Deliverable | Exit evidence |
|---|---|---|---|
| lex | `downto lex` | Complete VHDL-2008 lexical grammar, lossless, with recovery | Every corpus file round-trips with no lexical diagnostic. Malformed literals each have a stable code |
| parse | `downto parse` | Lossless syntax tree for the full VHDL-2008 grammar: design units, declarations, types, expressions and names, sequential and concurrent statements, generates, configurations, contexts, generic packages, protected types, PSL kept opaque | Every corpus file parses cleanly and reprints exactly. Recovery resumes at the next declaration or statement |
| index | `downto units` | Unit index across libraries, context clauses, duplicate and missing unit diagnostics, deterministic analysis order | Permuting the source order of every corpus design leaves the dump unchanged |
| bind | `downto bind` | Scopes and visibility: declarative regions, use clauses, selected and expanded names, homographs, overloadable declarations, labels, component and library lookup | Every name in the corpus links to a declaration or carries a diagnostic. Navigation agrees with the dump |
| types | `downto types`, `downto exprs`, `downto static`, `downto check` | Nominal types, subtypes and constraints, overload resolution in both directions, aggregates, attributes, conversions, staticness, implicit operators, STD and IEEE packages compiled from source | The corpus checks cleanly. Each rejection class has a negative fixture with both sites |
| eval | `downto eval` | Static and elaboration-time evaluation: expressions, constrained subtypes, sequential IR, interpreter for functions and procedures, intrinsics for the IEEE packages, limits | A loop-based clog2 computes a 10-bit address for depth 1024. Limits and failures have source-linked diagnostics. Every fixture and corpus design evaluates identically with and without intrinsics |
| elab | `downto elab` | Binding, generics, port associations, hierarchy, generates, configurations, blocks, processes and drivers | Every corpus top elaborates. Two identical children have separate identities. Fresh and incremental dumps agree. Initial values in generated blocks, subprograms and protected objects, and the defaults of unassociated generics, ports and parameters, are checked where they are elaborated or used |
| conform | – | Differential conformance and performance: the elaboration dump in the fact form of [0030](decisions/0030-tool-hierarchy-facts.md), compared with the facts extracted from pinned NVC and GHDL | Hierarchy, bindings, generate expansion, generic values, port modes and bounds for every corpus top agree with pinned NVC and GHDL, where they report them. Disagreements are recorded for standards review with the clause. Benchmarks report throughput and memory |
| serve | `downto lsp` | Language server over the same queries | Diagnostics, definition, references and hover agree with batch output after every edit |

Stages land in order. Later stages may start on the subset earlier stages already support. A stage keeps an explicit unsupported diagnostic for anything it does not yet handle. A silent acceptance is a defect.

Standard library selection: by default, analysis uses the `downto-stdlib` STD sources and the vendored IEEE packages, and `--std=none` leaves them out ([0011](decisions/0011-bundled-standard-libraries.md)). A project parses only the bundled files it reaches; the others are indexed from their manifests ([0017](decisions/0017-bundled-unit-manifest.md)). A host-selected IEEE source directory will be able to replace the vendored packages. Analysis will not access the network.

## Tests

Each stage owns a directory of Craft Lit fixtures in `crates/downto/tests/lit/<stage>/`. A fixture is one VHDL file with its RUN line and checks. Run one stage with `cargo test --test lit <stage>`. Fixtures are small and focused. Each has one reason to fail.

The corpus in `crates/downto/tests/corpus/` holds original, realistic VHDL-2008 designs. `cargo xtask corpus` analyses and elaborates every design with pinned NVC and GHDL and simulates every self-checking testbench, each in its own scratch directory; a run passes if it exits with status 0, ends by calling `std.env.finish` or `std.env.stop` at or before the stop time of 60 s, as each tool reports it, and prints the design's pass line. A tool that cannot handle a design, or one run of it, is exempted in the manifest with the reason ([0019](decisions/0019-corpus-simulation.md)). The corpus test runs every design through every completed stage. Negative, boundary and recovery cases live in the stage fixtures, never in the corpus.

`cargo xtask tool-facts DESIGN [N]` extracts the elaborated hierarchy of one corpus top from pinned NVC and GHDL as normalised facts and compares them ([0030](decisions/0030-tool-hierarchy-facts.md)). Its normaliser has unit tests on recorded tool output. It also compares downto's own facts of the same top with each tool's, outside the constructs downto leaves pending. It is run by hand, not in CI. A second pass will elaborate a generated wrapper around each top that reads every generic through an external name, so that NVC's generic values become comparable without a foreign interface.

The reject corpus in `crates/downto/tests/reject/` holds small, realistic designs with exactly one seeded semantic defect.
- **What it contains:** at least 300 cases spread over at least 40 defect classes listed in `classes.txt`. Each class has a one-line distinguishing criterion. Its stage is the first one that must diagnose the defect by its nature: names belong to bind; associations and typing to types; evaluation independent of instance generics to eval; anything that needs instance generics or the hierarchy to elab.
- **What the manifest records:** the defect's file, line and pinned text, each tool's rejection phase and message, and a positive twin: the same file with the defect line fixed.
- **Reference-tool gate:** `cargo xtask reject` requires both NVC and GHDL to reject every case at the recorded phase with the recorded message, without crashing, and to accept every twin. NVC's phases include design initialisation. Cases on which the tools disagree are kept in `disputed.txt` with both outputs summarised. They are not gated, and a change in either tool's verdict on them is reported.
- **Downto gates:**
  - Every case and twin parses cleanly and reprints exactly.
  - Each semantic stage adds one gate: downto rejects every case of that stage on the recorded line, and accepts its twin without a diagnostic. A case whose defect is a deviation of the strict mode table ([0033](decisions/0033-strict-mode.md)) is marked `strict`, and its gate runs in strict mode.
  - Every case and twin, every lit fixture, the corpus and the bundled libraries give the same facts in both modes. Strict mode adds only errors of the table.
  - The types gate lists the cases that declaration and expression typing reject on their line, with no cascade. The list holds the aggregate, allocator and aggregate target cases, the attribute name, attribute specification, group and alias designator cases, the protected method and dereference cases, the sequential and concurrent statement cases and the cases of generic and port maps, and grows until it holds every types-stage case. The aggregate rules that need values or staticness (choice coverage and overlap, directions, bounds, null ranges and local staticness beyond object names, [0020](decisions/0020-aggregate-typing.md)) follow the evaluator and use the static classification of [0027](decisions/0027-protected-access-and-staticness.md).
  - The eval gate lists the cases that static evaluation rejects on their line or a recorded site. It holds the cases that need operators, conversions, attributes, aggregate values and function calls, and the non-static choice and requirement cases that typing reports by LRM 9.4; it grows with case choice checks and choice coverage, until it holds every eval-stage case.
  - The elab gate lists the cases that elaboration of the root and of direct entity instances rejects on their line, and apart those whose defect is a generic value that belongs to its subtype and that it rejects where an instance uses that value, with the line of that report. It holds generic values, initial values and port associations outside their subtypes and the failures they cause in declarations; it grows with generate statements, component binding, external names and drivers, until it holds every elab-stage case.

Edit sequences compare incremental results with a fresh run at every stage that has a printer. Fuzzing targets the lexer and parser for losslessness and termination.

`cargo xtask bench` measures release-build wall time, lines per second and peak memory of every stage over the bundled sources and the corpus, and the time and query executions of re-analysis after a one-line edit. Each stage appends one line to its stage list. CI runs only its self-test; no threshold is set until the variance of the baseline is known.

## Slicing

One issue, one branch, one PR. An issue names its stage, requirement IDs, excluded work and the fixtures that prove it. A builder adds failing fixtures first. An independent reviewer reruns the stage suite at the reviewed commit and adds a counterexample. Extend Craft Lit in its own repository when a stage needs a directive the runner lacks, then pin the new revision here.
