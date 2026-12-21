# 0029 • A fixed-seed hasher for lookup-only maps

Context: name tables, report caches, narrowing memos, hiding and the typer keep hash maps keyed by names, region paths, declaration keys and ids. These maps are only looked up. None is iterated into output. The standard library's SipHash with a random seed resists keys crafted to collide, but it costs time. With SipHash, hashing was about a tenth of a sampled profile of corpus typing. Every key comes from the user's own sources: the files of a project, or the buffers an editor opens over the language server.

Alternatives:
- Keep `std::hash::RandomState` (SipHash).
- Depend on `rustc-hash` or `foldhash`. Both are already in `Cargo.lock` through salsa and hashbrown, so neither adds a crate to the build, but either is a new direct dependency.
- Write the hasher in the crate.

Decision: `base::FastHasher` is the multiply-rotate step that rustc uses for its own tables, with a fixed seed and no dependency. `base::FastMap` and `base::FastSet` use it for maps that are only looked up. A map whose iteration order reaches output keeps an ordered map instead.

Consequences:
- Measured as instructions retired (release build, `xtask bench-child`, this hasher against the same code with `RandomState`):
  - bundled sources: `bind` 3,580M → 3,339M (−6.7 %), `types` 9,473M → 8,970M (−5.3 %);
  - corpus: `bind` 15,258M → 14,175M (−7.1 %), `types` 25,212M → 23,347M (−7.4 %).
  - The review of this change measured −4.2 % for corpus `types` and −5.3 % for bundled `types`, on its own input set.
- The hasher does not resist collisions. A source file whose identifiers are chosen to collide could make lookups in these maps degrade towards linear scans, and so make binding and typing that file quadratic. This affects only the time to analyse the attacker's own file, in the process analysing it. It exposes no data and changes no result.
- Output does not depend on the hasher, because the maps are never iterated into output; their order with `RandomState` already varied between runs.
- If untrusted sources must be analysed within a time bound, switch the aliases back to `RandomState`; nothing else changes.

Supersedes no decision.
