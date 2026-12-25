# 0050 • Reuse of the bundled libraries within a process

Context: [0011](0011-bundled-standard-libraries.md) shares the parse, the AST ids and the unit summaries of each bundled file between the sessions of a process, and [0017](0017-bundled-unit-manifest.md) parses only the bundled files a project reaches. Each session still lowered every bundled unit and body it reached. The corpus measurement and the test workers create a session per design, so a sampled profile of corpus binding spent about 15 % of its time lowering STD and IEEE units again, and more dropping those results with each session. A single command line run also paid for work that no output needs: it decoded and copied all 22 IEEE files to read the few it reaches, allocated a string for every token of every file it parsed, and dropped its whole database before exiting.

Alternatives:

- Parse each bundled subprogram body only when a call reaches it. Lowering is already per body; the parse is per file. A deferred body would need a node kind that holds unparsed tokens inside a lossless tree, and a second parse entry point, for a cost that each process now pays at most once per body file.
- A form precomputed when the crate is built, such as serialised lowerings or content hashes. It would be a second representation to keep in step with the lowering, checked by tests. Computing just the content hashes in constant evaluation made a build of `downto-stdlib` take about 4.5 s more processor time, to save about 5 M instructions per start.
- Share the resolution and typing of bundled units between sessions. Those results depend on the project, since a host unit may duplicate a bundled one, and hold Salsa ids, which mean nothing in another database.

Decision:

- The lowering of each bundled design unit (item tree, declaration expressions, source map and processes) and of each bundled body is computed once per process and shared by every session, keyed by file id, content hash and the AST id of the unit or the body, as the parse is. Lowering reads only its own file, so this is sound while bundled files never change. `Session::take_bundled_computations` counts the results a session computed itself rather than took from an earlier session.
- An embedded IEEE file that is ASCII is used in place: its ISO 8859-1 decoding is the same text.
- A token of a frequent spelling refers to a static string instead of an allocated one: reserved words in lower case, single graphic characters, delimiters of two and three characters, and runs of spaces with or without a leading line feed. Spellings are compared as text, so a tree is equal whichever form its tokens take.
- The lexer reads ASCII characters without decoding UTF-8. AST id maps use the fixed hasher of [0029](0029-fast-hasher.md) and hash a kind's name without formatting it into a string; the ids are unchanged.
- The command line actions never drop their session: the process exits right after, and the operating system takes the memory back faster.

Consequences:

- Instructions retired, release build, `xtask bench-child`, before → after: corpus `bind` 11,371 M → 8,994 M (−20.9 %), `types` 19,518 M → 17,129 M (−12.2 %), `eval` 22,178 M → 19,662 M (−11.3 %), `elab` 36,177 M → 33,486 M (−7.4 %); bundled sources `hir` 1,020 M → 894 M (−12.4 %). Lexing runs at about 63 instructions per byte instead of 88, and the `parse` entry point at about 391 instead of 467.
- `downto eval` of a small design that uses NUMERIC_STD retires about 155 M instructions instead of 184 M, and `downto units` of a design without libraries about 37 M instead of 51 M.
- Every dump, diagnostic and exit status is unchanged on every lit fixture, corpus design, corpus top, reject case and twin, and the bundled sources, for every analysing action in both modes and with and without intrinsics.
- A process keeps the lowering of the bundled units it reached until it ends, at most that of the 27 bundled files.
- Resolution, typing and evaluation of bundled units remain per session. The first call into a bundled package body parses that body's whole file, once per process. Dropping a session still costs about a tenth of a cold corpus run; hosts that create many sessions pay it.

This record refines 0011 and 0017 and supersedes no decision.
