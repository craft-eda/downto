# 0008 • Statement and configuration syntax

Context: decision 0007 kept statement parts and configuration bodies as opaque token runs balanced by a scanner. Semantics, navigation and the corpus gate need the statements themselves (DT-03). The VHDL grammar is ambiguous in a few places that syntax alone cannot settle.

Alternatives:

- Keep the opaque scanner and parse statements lazily on demand. Two recognizers of the same structure would have to agree on every `end`, and recovery would differ between them.
- Decide `label : name ;` and PSL assertions with backtracking or symbol tables. Backtracking costs predictability on broken input. Symbol tables are not available to the parser and would make the tree depend on other files.

Decision: parse every sequential and concurrent statement, generate and configuration item with the same marker-based recursive descent as declarations, and remove the scanner.

- `label : name ;` becomes an AmbiguousInstantiationOrCall node that semantics resolves. Every other instantiation, call or assignment form is decided by the token after the name: `<=`, `generic`, `port`, `;` or `(`.
- A concurrent `assert` is PSL only when its tokens up to `;` contain something no VHDL expression holds (braces, `until`, `next`, suffix implication `|->` or `|=>`, repetition, a clock `@`, a top-level `|`, juxtaposed operands) or begin with a PSL keyword such as `always`. PSL directives stay token runs, as PSL declarations and verification units do.
- Closing an unclosed construct uses a stack of open statements in the parser. An `end` whose reserved word belongs to an enclosing statement, a design unit or a subprogram, or a bare `end [name];` directly before another unit, is left to its owner, so one missing `end` gives one diagnostic. An `end` that closes nothing open is skipped only when the innermost construct still finds its own `end` later.
- The nesting limit of 63 levels applies to statements and configuration items. Beyond it, the statement and everything nested in it is skipped iteratively by counting the compound statements it opens and the `end`s that close them.

Consequences: the tree exposes every statement with typed accessors, and the corpus gate checks that legal designs parse without diagnostics and reprint exactly. PSL detection is a token heuristic: a VHDL condition that calls a function named like a PSL keyword, such as `always(x)`, is read as PSL. Semantics owns the remaining ambiguity and statement legality beyond syntax, such as passive processes in entities or `wait` in functions. Supersedes the opaque statement part of decision 0007.
