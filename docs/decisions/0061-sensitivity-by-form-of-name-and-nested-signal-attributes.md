# 0061 • Sensitivity by the form of a name, nested signal attributes and ambiguous prefixes

Context: LRM 10.2 builds the sensitivity set of `all`, of a concurrent assignment and of the other statements equivalent to a process from the form of each name in an expression. The set took the expressions of the outermost link of a name only, so `m(i)(j)` gave `m` and `j` but not `i`, and it did not know an implicit signal of an implicit signal, as `s'delayed(1 ns)'delayed(1 ns)`, which gave nothing. The attributes of signals nest without parentheses, as other names do (LRM 8.1, 8.6), so the nesting limit of the parser does not bound them. Typing followed each on the native stack, and beyond 512 deferred the name for a reason that has no diagnostic. A selected name whose prefix has several interpretations that fit was deferred without a diagnostic, or reported as a mismatch of a type with itself.

Alternatives:

- Take every signal that a name reads, whatever the form of the name: `n(k).v` would wait on `k`. That is the set a simulation of combinational logic wants, but not the set of LRM 10.2, which fixes when a process resumes.
- Take only the expressions of the outermost link, or only those of the whole name when all its links are indexed names. LRM 10.2 speaks of all expressions in the indexed name, and its prefixes are in it.
- Give the implicit signal of a name whose prefix is not static, as `m(i)'delayed` with a signal `i`, as an implicit signal of the static part, `m'delayed`. That is another signal than any prefix of the name; the longest static prefix is a prefix (LRM 8.1), here `m`.
- Bound the nesting of signal attributes with a diagnostic, as that of `'BASE`, `'SUBTYPE` and `'ELEMENT` is. No clause sets a length, and a loop costs no more than the limit.
- Report an ambiguous prefix at the selected name. The interpretations belong to the call at the root of the prefix (LRM 12.5), and that is the name a reader has to change.

Decision:

- The rule of 10.2 is applied to a name by its own form, its outermost link:

| Name of a signal | Adds to the set |
|---|---|
| simple, expanded, external | its longest static prefix |
| selected, `n(k).v` | its longest static prefix only, `n`: the signals in the index expressions of its prefix are left out |
| indexed, `m(i)(j)`, `n(k).w(j)`, `m(lo to hi)(j)` | its longest static prefix, and what the rule gives for every expression in the name, those in its prefixes included |
| slice, `m(i)(j to 3)` | its longest static prefix, and what the rule gives for the expressions of its own discrete range: `i` is left out |
| attribute that denotes a signal, `s'delayed(t)` | the longest static prefix of the attribute name, which is that name when its prefix is static; nothing for `t` |
| any other attribute | what the rule gives for the prefix |

- An element or slice of an implicit signal is a name of a signal like any other, so `v'delayed(1 ns)(2)` adds that element only.
- An expression in a name is a name or expression with a form of its own: in `m(n(i).v)(j)` the first index is a selected name, which adds `n` and not `i`.
- The rule has no form for a name of a variable, a constant or the result of a call. The expressions in it are primaries of the expression, and the rule is applied to each, so `rom(addr)` waits on `addr`.
- The set of a subprogram of a process with `all` leaves out the members of formal signal parameters (LRM 11.3), not the signals that index them.
- An attribute of a prefix that is a value is a link of a chain of names ([0058](0058-long-names-and-wide-types.md)): typing, static classification, evaluation, the sensitivity rule and the names of implicit signals follow it in a loop.
- An attribute name whose prefix typing left at one of its limits is deferred for that limit, so the warning DT0418 names it.
- The interpretation of the prefix of `.all` and of a record element is chosen as that of a call: the one legal interpretation among those that fit (LRM 9.3.6, 12.5). Several are DT0305 at the name or call at the root of the prefix that has them.

Consequences:

- Nested signal attributes have no limit: a name of 100,000 of them, as a value, a prefix, a member of a sensitivity list and in the sets of `all` and of concurrent statements, runs on a stack of 2 MiB in work linear in them (`nested_signal_attributes_run_on_a_small_stack`). The sensitivity set of a name is found in work linear in its links and index expressions (`sensitivity_is_linear_in_the_index_expressions_of_a_name`, `sensitivity_is_linear_in_the_links_of_a_name`).
- The elaboration dump names an implicit signal by its prefix and attributes, without the expression after an attribute, so two that differ in that expression only are listed once.
- A chain of more than 121 `'BASE`, `'SUBTYPE` or `'ELEMENT` attributes is still deferred, with DT0418.
- An alias of an implicit signal is in the set, but printed `?`.
- Revert path: the change alters no stored data, so reverting the commits restores the earlier behaviour.

This record supersedes no decision. It extends the links of 0058 to attribute names and states the sensitivity rule of [0039](0039-processes-and-drivers.md) by the form of each name.
