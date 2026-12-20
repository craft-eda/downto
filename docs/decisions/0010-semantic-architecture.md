# 0010 • Semantic architecture

## Context

The front end parses all of VHDL-2008 into a lossless tree. The binding and type-checking prototype behind `Session::bind` rebuilds a whole-project index for every request, compares types by source span and has no notion of generics, evaluation or elaboration. DT-02 to DT-05 need cross-file analysis that repairs failed lookups incrementally, type identity that distinguishes generic instances, evaluation during elaboration and deterministic results. These choices are expensive to reverse, so they are recorded before the stages that depend on them.

## Decision

**One library crate, layered by modules.** `crates/downto` holds the semantic stack as modules, each importing only modules in earlier layers. `tests/layering.rs` scans every `crate::` path and enforces the table. The command-line and language-server binaries live under `src/bin/downto/`, so host-only dependencies stay out of the semantic modules. Crates are split later only where size or independence demands it, most likely at evaluation and elaboration.

| Layer | Holds |
|---|---|
| `base` | file ids, spans, case-folded names, owned diagnostics |
| `lexer`, `syntax`, `parser` | lossless tokens and tree |
| `db` | Salsa inputs and the database trait |
| `index` | AST ids, units per file and library, unit lookup, context clauses, dependency order |
| `hir` | offset-free item trees, declaration expressions, bodies, source maps |
| `resolve` | visibility, use clauses, expanded names, labels |
| `ty` | type and subtype interning, instance contexts, implicit operators |
| `infer` | value-free typing, overload resolution, static obligations |
| `ir` | sequential IR |
| `eval` | values, direct evaluator, interpreter, intrinsics, effects |
| `validate` | discharge of static obligations |
| `elab` | instance tree, binding, configurations, generates, drivers |
| `dump` | one deterministic printer per stage |
| `api` | sessions and owned results, no Salsa types |

**Name-based unit identity.** A unit is identified by library, kind, primary name and optional architecture name, never by file. Duplicates share an identity and are distinguished by their source. Names fold basic identifiers to lower case, including ISO 8859-1 letters, and keep extended identifiers verbatim. Output is ordered by names and positions, never by interned values or hash order.

**Stable AST ids.** Syntax nodes compare structurally, so they are never map keys. Item-like nodes (units, declarations, interface elements, concurrent statements, generate alternatives, configuration items) get a file-local id hashed from the parent's id, the node kind, the folded name or label and the ordinal among siblings with the same key. Edits elsewhere in the file keep the id. A pointer of kind and range finds the node again.

**The primary/secondary split is the interface firewall.** Every query above parsing is free of byte offsets and refers to positions as a unit plus an ordinal path. Salsa's early cutoff then stops an edit inside one unit's body at the first unchanged result. Unit summaries, library unit maps and lookups stay valid, and later the item tree of a package declaration does too. Spans are attached only when results are reported.

**Memoised lookups.** `lookup_unit` and later `resolve_name` are queries whose `Missing` answers depend on the library map, so a newly added unit repairs them, and an unchanged answer keeps dependents valid.

**Value-free inference with obligations.** Overload resolution never needs a value. Case coverage, static range checks and other value-dependent rules become obligations that a layer above evaluation discharges. This keeps typing and evaluation acyclic.

**Generics by substitution.** An uninstantiated unit is checked once. Type identity is a declaration together with an instance context, so two instantiations with equal actuals yield distinct types. Member signatures seen through an instance are substituted lazily.

**STD and IEEE are ordinary source.** They are analysed like user files. A small language-item table and an intrinsic table are keyed by resolved declaration identity in files of trusted origin with a pinned hash. A user function with a standard name is never accelerated.

**Elaboration is a driver, not a query.** It runs over a snapshot, calls the memoised pure queries and keeps per-run caches, because it is effectful and ordered.

**Diagnostics are part of query results**, never Salsa accumulators. The new diagnostic type owns its message and related notes. Codes are grouped: DT00xx lexical, DT01xx syntax, DT02xx units and visibility, DT03xx types, DT04xx static evaluation, DT05xx limits and effects, DT06xx elaboration and binding. Existing codes keep their meanings.

**Command line.** `downto <action> [options] [LIB=]PATH…`, library `work` by default. Each stage adds an action with a deterministic dump. Exit status 0 is clean, 1 means diagnostics, 2 means usage or I/O errors.

## Alternatives

- One crate per layer enforces layering with the compiler, but every interface change touches several manifests before the interfaces are known. A test gives the same guarantee now.
- File-based unit identity is simpler, but moving a unit between files would change every dependent.
- Rebuilding the index per request, as the binding prototype does, is correct but makes every keystroke cost a project-wide rebuild.
- Per-instance re-analysis of generics fits a batch compiler but multiplies memoised work and blurs type identity.
- Built-in STD and IEEE declarations avoid a bootstrap, but duplicate the standard and hide user overrides.

## Consequences

Interfaces between layers stay narrow and testable, and later stages land in disjoint modules. Offset-free results need a translation step to report spans. Hashed AST ids may collide; collisions are resolved deterministically in tree order. The bundled STD and IEEE files enter each project as inputs built by `api` ([0011](0011-bundled-standard-libraries.md)). Instance contexts and types are interned for the life of a session, which needs measuring in long editor sessions.

This record refines [0002](0002-salsa.md): Salsa now covers project inputs and cross-file queries, not only per-file syntax. It replaces the DT2.1 rule to rebuild the index per binding request for the new index. It supersedes the span-based identity of [0004](0004-type-identity.md) once the `ty` layer replaces the binding prototype, which keeps its current behaviour until then.
