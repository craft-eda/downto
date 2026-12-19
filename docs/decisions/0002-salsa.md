# 0002 • Cache syntax by source file

## Context

Interactive consumers need to change one buffer, retain earlier results and avoid rebuilding unrelated files. The standalone parser borrows its source text. Holding a borrowed parser result across an edit would tie callers to the lifetime of the old buffer.

## Decision

Use Salsa 0.29 internally with the macros feature. Keep the existing standalone parser for one-shot use. The host supplies stable source IDs within a session. Use a separate input per file and perform parsing and indexing together when that file is requested. Return owned, shared analysis data with the text needed to interpret its byte spans. A retained result describes one file at one revision. It makes no claim about other files.

Keep Salsa types out of the public API. A change within a file may recompute its entire syntax. Avoid fine-grained tracking until measurements identify a need. When name resolution crosses file boundaries, introduce explicit interface and lookup queries, including dependencies on unsuccessful lookups. Do not use this syntax cache as a cache of elaborated objects or impure results.

## Alternatives and consequences

A manual revision counter would be enough for a single parse. Salsa lets later dependent queries track their reads without a second invalidation mechanism. It adds transitive build dependencies. Keep Cargo.lock under review and test the library on wasm32-unknown-unknown. Check result reuse on unchanged inputs separately from equivalence to parsing fresh text. A new session starts empty. There is no disk cache.
