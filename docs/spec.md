# Downto • Founding specification

Draft 0.1 · Review before implementation · Stable Rust 2024 · Proposed MIT OR Apache-2.0 for original code

## DT-01 • Product contract

Build a general-purpose VHDL analysis and elaboration library. SiliconCraft is the first consumer. The standalone CLI and minimal language server exercise the same public Rust API. A simulator, synthesis eligibility, hardware inference, mixed-language coordination, package management, vendor project import, JIT and persistent semantic caches are outside the initial project.

Implement VHDL-2008 first. Design for IEEE 1076-2019, including mode views. Track 1993, 2000 and 2002 profiles separately. Aim for full language coverage including sequential code used during elaboration. Use strict semantics by default. Identify vendor extensions explicitly. Unsupported inputs receive a diagnostic. Keep PSL syntax for later consumers where possible.

The [stdio adapter](decisions/0003-stdio.md) implements initialization, full document sync, push diagnostics, definition requests, shutdown and exit. Use UTF-16 positions, opaque URIs and optional initializationOptions.libraries mapping exact URIs to logical libraries (default work). Bind all open documents after each accepted change. Ignore stale versions and unsupported ranged updates. Clear diagnostics on close and rebind the remaining buffers. No project discovery. Limit framed headers to 8 KiB and each incoming message body to 16 MiB. Invalid framing terminates the server.

## DT-02 • Inputs and binding

The host provides a snapshot of logical paths, text, target library per source, edition, compatibility options, bindings, generic overrides, permitted virtual files, limits and cancellation. No required host I/O. The root request selects an entity and optional architecture or configuration. Return diagnostics with source spans and an immutable result. A partial IDE answer cannot masquerade as successful elaboration.

Index primary and secondary units before demand-driven analysis. Preserve context clauses per design unit and WORK relative to the current library. In native unordered mode diagnose duplicate units. Honor explicit VHDL bindings and configurations. Where architecture selection would otherwise rely on absent analysis history, use an applicable host default, the sole candidate or a diagnostic listing candidates. Document this as project policy. Ordered mode separately models analysis history, replacement and obsolescence. Never choose by traversal or thread order.

A check request examines the supplied project. An elaboration request follows the selected root and its required dependencies. Distinguish unrelated diagnostics from failures that invalidate the root.

### DT2.1 implementation boundary

Bind a host-supplied list of files in two passes. Collect primary and secondary declarations before resolving references. Fold ASCII case, map WORK relative to each file and scope architecture names by entity. A library prefix on an import must be WORK, STD or declared earlier in that unit’s context. The host supplies library contents, including any standard packages. A lookup into an ambiguous or missing primary returns a diagnostic without choosing a target.

Keep syntax snapshots and byte ranges together for navigation. Sort diagnostics by source ID and offset. Rebuild this index per binding request so newly added files repair prior misses. This covers simple unit references only. Full visibility within bodies, inherited declarations, general package members, dependency cycles and configuration binding remain future work.

For DT2.2 resolve one selected member or all directly declared constants per use clause. Resolve initializers in declaration order, before introducing the current declaration. Normalize ASCII case and deduplicate repeated imports by declaration span. A local declaration hides imported homographs. Missing (DT0206) and ambiguous (DT0207) references have no definition link. Flag repeated local declarations (DT0208) and direct self-imports (DT0209). Check navigation independently of numeric evaluation.

## DT-03 • Representations and queries

| Representation | Retained information | First verification |
|---|---|---|
| Lossless syntax | Tokens, trivia, malformed input, missing tokens and spans | Exact round trip and recovery at next design unit |
| Arena HIR | Declarations, scopes, expressions, ambiguous applications and source map | Stable dump across equivalent sessions |
| Typed bodies | Resolved declarations, subtype constraints, staticness, overload decisions | Context-sensitive calls, indexing and conversions |
| Sequential IR | Typed operations, control flow, calls, checks and source provenance | Interpreter agrees with direct evaluation |
| Elaborated design | Instances, bindings, concrete objects, ports, drivers, processes and origins | Same specialization, distinct instance identities |

Start with a handwritten lexer and recursive descent parser. Use compact local IDs and immutable tables. Keep semantic results outside syntax nodes. Use Salsa behind the API for file parsing, unit indices, interfaces, bodies and pure derived results. Track lookup failures so newly introduced declarations invalidate older answers. Separate interface dependencies from body evaluation. Avoid recording a query per expression. Keep semantic and evaluation interfaces acyclic at the crate level. Begin with modules and split crates as independent responsibilities become clear.

Snapshots support independent sessions, cancellation and bounded concurrency supplied by the host. Deterministic dumps must avoid addresses and allocation order. Expose a printer per stage. Keep the core portable to WebAssembly. Do not require LLVM.

### DT0.3 lexical boundary

Following the [lexical decision](decisions/0006-lexical.md), lex IEEE 1076-2008 clause 15 into one flat token kind per reserved word, identifier form, literal form and delimiter. Concatenating the token spans reproduces any input exactly. Map each UTF-8 scalar U+0000 to U+00FF to the ISO 8859-1 character with that code. Comments and tool directives accept any scalar. Elsewhere other scalars (DT0001) and graphic characters that begin no token (DT0018) become single invalid tokens. Space, no-break space, tab, line feed, vertical tab, form feed and carriage return separate tokens. Line feed, vertical tab, form feed and carriage return end a line. Line comments, string literals, extended identifiers, bit string literals and tool directives end before it.

The 115 VHDL-2008 reserved words, including the PSL words, are matched ignoring ASCII case. Later editions' words such as view remain identifiers. Basic identifiers use ISO 8859-1 letters, digits and single interior underscores (DT0003). Extended identifiers double interior backslashes and must be nonempty (DT0006, DT0007). Decimal literals take an optional fraction and exponent. A dot needs a following digit, so `1..2` stays a range. Based literals need a base from 2 to 16 and digits below it (DT0009 to DT0011). Underscores in literals must be single and interior (DT0004). An integer literal cannot have a negative exponent (DT0016). Adjacent identifiers, reserved words and abstract literals need a separator (DT0012).

An apostrophe is a tick after an identifier, `)`, `]`, `all` or `subtype`. The reserved word `subtype` is never followed by an apostrophe except as the attribute `x'subtype`, which can be a type mark. `range` is excluded because `x'range` never prefixes an apostrophe while `character range 'a' to 'z'` needs character literals. Otherwise an apostrophe, one character and an apostrophe form a character literal. String literals double their delimiter (DT0005). Bit string literals accept an optional length, the specifiers B, O, X, D, UB, UO, UX, SB, SO and SX, and any graphic characters except digits outside the base (DT0013, DT0014, DT0017). A length prefix followed by one or two letters and a quote is always a bit string. Literals contain only graphic characters (DT0008). Accept the replacements `!` for `|`, `%` for string and bit string quotes and `:` for both `#` in based literals. A literal delimited by `%` cannot contain a quotation mark (DT0019). A string, extended identifier or bit string cut by a vertical tab or form feed keeps the rest of its physical line, so recovery reports one diagnostic. Braces lex as delimiters for PSL. PSL compound operators such as `|->` are left to the parser. Tool directives run from a grave accent and an identifier to the end of the line (DT0015) and are trivia with comments and whitespace. Delimited comments do not nest (DT0002). The lexer does not compute literal values. The checker evaluates integer decimal literals with a nonnegative exponent and rejects real literals (DT0105) and values beyond signed 64 bits (DT0103).

### DT0.4 syntax boundary

Following the [syntax tree decision](decisions/0007-syntax-tree.md), parse each file into one lossless concrete syntax tree. Every token, including whitespace, comments, tool directives and invalid characters, belongs to exactly one node, so printing the tree reproduces the input byte for byte for any input. Expected but absent tokens are zero-width markers and absent constructs are empty Missing nodes, both placed directly after the previous significant token, where their diagnostic points. Unparsable tokens sit in Error nodes. Byte ranges follow from token lengths. `downto tree` prints an indented dump with node kinds, byte ranges and token spellings, omitting trivia. Indentation stops at 64 levels; deeper lines carry their depth as `[N]`, so output stays linear in the input for any nesting.

The grammar covers IEEE 1076-2008 clauses 3 to 9 and 13: design files and context clauses (library, use and context references), context declarations, entities with generic and port clauses, architectures, packages with generic clauses and generic maps, package bodies, package instantiations, and every declaration of those regions. This includes all type definitions (enumeration, integer and floating ranges, physical with units, constrained and unbounded arrays, records, access, file, protected declarations and bodies, incomplete types), subtype indications with resolution functions, array element and record resolutions and range, index, array element and record constraints, object declarations, interface lists with all classes and modes and 2008 interface types, subprograms and packages, subprogram declarations, bodies and instantiations (operator designators, pure and impure, generic subprograms and the parameter keyword), aliases with signatures, attribute declarations and specifications, components, groups, disconnection and configuration specifications.

Names and expressions follow LRM 8 and 9.1. Precedence from loosest to tightest is `??` on a primary, logical, relational, shift, sign and adding, multiplying, then `**`, `abs`, `not` and unary logical operators. Logical operators chain only when identical and never for nand or nor. Relational, shift and `**` operators do not chain. A sign begins a simple expression and applies to its first term. Each violation is parsed in the obvious shape and reported once (DT0106). Names include simple, operator symbol, selected (with character, operator and `all` suffixes), attribute (with signature), and external names with absolute, relative and package pathnames. `prefix(...)` is one Application whose association list may hold named, positional, `open`, conversion formals, ranges and discrete subtype indications. Calls, indexing, slices and conversions are distinguished later. Aggregates with choices, parenthesized expressions, qualified expressions, allocators, all literal kinds and physical literals complete the primaries.

Statement parts of entities, architectures and subprogram bodies are OpaqueStatements nodes. The body of a configuration declaration is an OpaqueConfiguration node. PSL verification units are VerificationUnit token runs. The scanner balances every construct that owns an `end`, including if and case generate alternatives, so the enclosing unit or subprogram always finds its own `end`. A construct still open at a design unit header or the end of input is reported once. PSL property, sequence and clock declarations in declarative parts are reported as unsupported (DT0108).

A declarative item that its region does not permit keeps its node and is reported (DT0107). A package declared directly or indirectly inside a subprogram body, process or protected type body permits ordinary variables and rejects shared variables. The parser also reports `shared` before anything but `variable`, purity on a subprogram instantiation, a range where an expression is required, and a qualified expression whose prefix is not a simple, selected or attribute name (DT0101). Whether a name denotes a type, a range attribute or a resolution function is decided by semantic analysis. Closing designators must repeat the opening designator, ignoring ASCII case except for extended identifiers. A mismatch is reported (DT0102) and the construct is kept. A reserved word where an identifier is expected is reported at that word and kept as the intended name. After an error the parser reports nothing further until it consumes a semicolon or begins a recognized declaration or unit. It never reports a syntax error at or just after a token the lexer already reported. Declarative parts resynchronize at the next declaration keyword, `begin`, `end` or design unit header. A record, protected type declaration or subprogram body that meets `end` followed by the closing word of an enclosing construct is reported unclosed once and leaves that `end` to its owner. A record also ends at the first token that cannot start an element declaration, and a protected type declaration that no `end protected` closes ends at the first item it cannot contain. An interface list missing its `)` ends at `return`, `is`, `port`, `generic`, `begin` or `end`. Parenthesized constructs and nested declarative regions are limited to 63 levels. The level beyond that becomes one error node (DT0104).

Index a design unit when its name is well formed and its final semicolon is present, even if its body contains errors. The index records the kind, name, span, the target entity or uninstantiated package, and the preceding library and use clauses. Binding considers entities, architectures, packages and package bodies.

| Code | Meaning |
|---|---|
| DT0100 | Tokens outside any design unit |
| DT0101 | Expected token or construct is absent, or a reserved word stands for an identifier |
| DT0102 | Closing designator differs from the opening one |
| DT0104 | Nesting limit exceeded |
| DT0106 | Operator sequence needs parentheses |
| DT0107 | Declaration not permitted in this declarative region |
| DT0108 | Valid syntax not yet supported by the parser |

### DT1.2 implementation boundary

The [first Salsa integration](decisions/0002-salsa.md) caches a complete syntax result per source ID. Session owns the inputs. Its analyze method returns a shared immutable result or None for an unknown source. Lookups in that result describe the same source revision even after edits. Changing one buffer invalidates that file's parse. Whole-project snapshots, cross-file dependencies, cancellation and within-file incremental parsing remain future work.

## DT-04 • Types and resolution

Separate nominal type identity, structural representation, subtype constraints, resolution and storage. Preserve symbolic generic-dependent bounds, direction, null ranges, dimensions, partially constrained arrays and records. Fresh generic package instances can introduce distinct types even with identical arguments. Carry the declaring instance in identities where required.

Resolve visibility and overloads using candidate propagation in both directions subject to the edition's permitted contexts. Keep rejection reasons. Test ambiguous and ill-typed cases separately. Classify staticness using language rules independently of whether the evaluator happens to compute a value. Recover through explicit error values and suppress cascades without losing unrelated errors.

### DT3.1 implementation boundary

Use [snapshot-local type identity](decisions/0004-type-identity.md). Accept integer types with signed decimal bounds, scalar subtype indications, one-dimensional arrays with literal integer index ranges, constants and zero- or one-parameter function specifications in packages and entities. Bounds and literal values currently fit signed 64 bits. Preserve direction and null ranges. Reject incompatible non-null scalar constraints. No evaluation of named values or function bodies.

Collect declarations in lexical order. Resolve explicit type marks across the input set before checking initializers. An unhidden integer denotes the built-in type. Use the DT2 local-before-imported lookup subset. DT3.2 refines function visibility as described below.

An expression is a signed decimal, a simple name or one application with a decimal or constant as its argument. Use nominal argument and expected result types to distinguish calls from indexing an array constant or a parameterless function result. Literal range checks on direct initializers and indices follow type selection. Retain rejected candidates. Distinguish invalid marks (DT0300/DT0301), no match (DT0302), incompatible constraints (DT0303), out-of-range literals (DT0304), ambiguity (DT0305) and cyclic type definitions (DT0306). Report valid syntax outside this subset once per design unit, at its first such construct, with the number of such constructs in the unit (DT0307). Skip declarations that contain syntax errors without further diagnostics. Related sites identify declared result types. Generic bounds remain deferred.

### DT3.2 implementation boundary

[Expression representation and selection](decisions/0005-expressions.md) cover nested single-argument applications, grouped expressions, leading signs, abs, addition, subtraction, multiplication, division, mod, rem and exponentiation. Use VHDL arithmetic precedence. Exponents require the predefined integer type or a universal integer. Other binary operands must agree on one integer base after contextual typing. Apply a visible integer type or subtype mark to a uniquely interpretable integer expression for an explicit conversion. No conversions involving arrays. Use the DT3.1 literal range checks on direct signed literals and indices, including parentheses. Arithmetic, conversions and function calls do not execute. Value-dependent checks await evaluation.

Keep imported functions when a local function of the same name has a different parameter or result base. Identical profiles use the local declaration. Repeated imports of the same declaration count once. Other visibility rules remain at DT3.1 scope. No user-defined operators, multi-argument calls, selected expression names or chained applications such as f(x)(y). The parser bounds grouping and application nesting to 63 levels (DT0104).

## DT-05 • Execution and elaboration

Evaluate simple expressions directly. Lower needed bodies lazily to shared sequential IR interpreted in Rust. Share checked arithmetic, bounds, arrays, records and calls. Preserve language limits even with wide internal intermediates. Model activation frames, mutable locals, object lifetimes and effects. Leave scheduling, event advancement and suspension to a future simulator.

Compile versioned STD and IEEE sources with explicit bootstrap support for predefined semantics. Track origin and redistribution terms before bundling. Accelerate eligible operations only by resolved trusted declaration identity and version. Compare with acceleration disabled. A user-defined function of the same name must retain its own behavior.

Keep impure execution ordered and session-local. Record file contents and failed lookups as dependencies. Do not memoize observable effects as pure values. Reject undeclared file access. Bound instructions, recursion, allocated storage and generated hierarchy with source-linked diagnostics. Never cache cancellation as a semantic error.

Bind the root and children, evaluate associations and constraints, expand generates, create fresh objects and establish connectivity. Reuse templates only when every relevant dependency is accounted for, including actual port bounds, generic identities and configuration. Evaluate instance-sensitive attributes and effects per occurrence. Preserve hierarchy and source paths. The SiliconCraft adapter owns Word IR lowering and any flattening.

## DT-06 • Correctness and performance

Use native Rust tests, shared Craft Lit fixtures and selected UI snapshots. Preserve VHDL line numbers. Verify exact diagnostics and reject unexpected ones. Maintain requirement IDs mapped to edition, clause, support status and positive, negative, boundary and differential cases. Pin GHDL and NVC and record disagreements for standards review. Compare equivalent phases. Exclude simulation-only tests from elaboration results. Never vote on legality.

For edit sequences compare normalized results with fresh compilation after every edit. Repeat with different worker counts, source permutations in unordered mode, specialization sharing off and intrinsics off. Fuzz malformed inputs and minimize regressions. Test a browser-compatible build and each supported native platform.

Track single-core throughput, peak memory, allocations, incremental latency, cold and warm timings and parallel efficiency. Report tool revisions, corpus hash, hardware, thread budget and library preparation costs. Start with small synthetic cases and two available real designs once identified. Optimize 8–16 cores first and measure scaling to larger machines. Set regression thresholds only after baseline variance is known.
