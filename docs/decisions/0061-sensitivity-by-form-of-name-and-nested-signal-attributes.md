# 0061 • Sensitivity by the form of a name, nested signal attributes and ambiguous prefixes

Context: LRM 10.2 builds the sensitivity set of `all`, of a concurrent assignment and of the other statements equivalent to a process from the form of each name in an expression. The set took the expressions of the outermost link of a name only, so `m(i)(j)` gave `m` and `j` but not `i`, and it did not know an implicit signal of an implicit signal, as `s'delayed(1 ns)'delayed(1 ns)`, which gave nothing. The attributes of signals nest without parentheses, as other names do (LRM 8.1, 8.6), so the nesting limit of the parser does not bound them. Typing followed each on the native stack, and beyond 512 deferred the name for a reason that has no diagnostic. A selected name whose prefix has several interpretations that fit was deferred without a diagnostic, or reported as a mismatch of a type with itself.

Alternatives:

- Take every signal that a name reads, whatever the form of the name: `n(k).v` would wait on `k`. That is the set a simulation of combinational logic wants, but not the set of LRM 10.2, which fixes when a process resumes.
- Take only the expressions of the outermost link, or only those of the whole name when all its links are indexed names. LRM 10.2 speaks of all expressions in the indexed name, and its prefixes are in it.
- Give the implicit signal of a name whose prefix is not static, as `m(i)'delayed` with a signal `i`, as an implicit signal of the static part, `m'delayed`. That is another signal than any prefix of the name; the longest static prefix is a prefix (LRM 8.1), here `m`.
- Bound the nesting of signal attributes with a diagnostic, as that of `'BASE`, `'SUBTYPE` and `'ELEMENT` is. No clause sets a length, and a loop costs no more than the limit.
- Follow the text to the letter and add nothing for a name of no signal. `y <= rom(addr)` would then be computed once and never again.
- Read 11.3 as adding the nested expressions. For an assignment in a process with `all`, it applies the rule to each expression occurring in the assignment, those in the index and slice names of the target included. Read so that an index expression inside a name of the value is such an expression too, `k` in `n(k).v` would be in the set. But then 10.2 would need no items of its own for the expressions in indexed and slice names, as each would be reached anyway, and what the items leave out would come back for assignments alone, and not for the conditions and other statements beside them. So the expressions of an assignment are those of its value, its delays and the index and slice names of its target, each taken whole, and 10.2 alone decides what is taken from inside one. The mention of the target is needed since the target is a name that is written, not an expression.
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
| any other attribute | what the rule gives for the prefix, and for the actual of a call of it |

- An element or slice of an implicit signal is a name of a signal like any other, so `v'delayed(1 ns)(2)` adds that element only.
- An expression in a name is a name or expression with a form of its own: in `m(n(i).v)(j)` the first index is a selected name, which adds `n` and not `i`.
- The set goes beyond the text of 10.2 for three forms, for which its list gives less. They are listed with what the text gives in the [specification](../spec.md#sensitivity-sets-beyond-the-text):
  - A name whose prefix denotes no signal, as `rom(addr)` with a constant `rom`. The rule is applied to each primary, and this primary is an indexed name, but the item for indexed names asks for a prefix that denotes a signal. The expressions inside are not primaries of the expression in the sense of the rule: if they were, so would `k` be in `n(k).v`, and the items for selected and slice names could leave nothing out. The text gives nothing; downto applies the rule to every expression in the name, so `rom(addr)` waits on `addr`. A combinational process that reads a table or a variable by a signal would otherwise never see the signal change.
  - An external name of a signal, which is neither a simple, an expanded nor a selected name (8.7). downto adds the signal.
  - The prefix of an attribute that is a function and is called, as `v'length(1)`. An expression after such an attribute is no part of the attribute name but the actual of a function call (8.6, 9.3.4), so the item for function calls applies, which takes the actuals only: `integer'image(i)` gives `i`, and `v'length(1)` nothing. The item for attribute names, which takes the prefix, covers `v'length`. downto adds what the prefix gives in both, so that the two ways to write the length of the first dimension wait on the same signals. The type mark of a conversion is treated alike: `v'subtype(w)` gives `v` beside the `w` of the text.
- A sensitivity set decides when a process resumes and not whether a text is legal, so these forms have no diagnostic, in strict mode neither ([0033](0033-strict-mode.md)).
- The set of a subprogram of a process with `all` leaves out the members of formal signal parameters (LRM 11.3), not the signals that index them.
- An attribute of a prefix that is a value is a link of a chain of names ([0058](0058-long-names-and-wide-types.md)): typing, static classification, evaluation, the sensitivity rule and the names of implicit signals follow it in a loop.
- An attribute name whose prefix typing left at one of its limits is deferred for that limit, so the warning DT0418 names it.
- An attribute name whose prefix no interpretation fits is illegal, and the prefix is typed for its report: `k'delayed'event` with a constant `k` is one DT0330, at `k'delayed`. The prefix of an attribute of 16.2.4 denotes a signal, which only `'DELAYED`, `'STABLE`, `'QUIET` and `'TRANSACTION` of a signal do among the attributes, so `s'event'delayed` and `s'last_value'stable` are DT0330.
- What the rule of the disputed family (0016) finds of an expression is kept with it, so a name with several interpretations that go through all its links is typed in linear work.
- The names of a set are in the order in which they begin in the text, in `all` as in the sets of concurrent statements. In `all`, those of the subprograms the process calls follow those of its statements.
- The interpretation of the prefix of `.all` and of a record element is chosen as that of a call: the one legal interpretation among those that fit (LRM 9.3.6, 12.5). Several are DT0305 at the name or call at the root of the prefix that has them.

Consequences:

- Nested signal attributes have no limit: a name of 100,000 of them, as a value, a prefix, a member of a sensitivity list and in the sets of `all` and of concurrent statements, runs on a stack of 2 MiB in work linear in them (`nested_signal_attributes_run_on_a_small_stack`). The sensitivity set of a name is found in work linear in its links and index expressions (`sensitivity_is_linear_in_the_index_expressions_of_a_name`, `sensitivity_is_linear_in_the_links_of_a_name`).
- The elaboration dump names an implicit signal by its prefix and attributes, without the expression after an attribute, so two that differ in that expression only are listed once.
- A chain of more than 121 `'BASE`, `'SUBTYPE` or `'ELEMENT` attributes is still deferred, with DT0418.
- An alias of an implicit signal is in the set, but printed `?`.
- Revert path: the change alters no stored data, so reverting the commits restores the earlier behaviour.

[0073](0073-index-expressions-in-prefixes-and-sensitivity.md) adds the signals in the index expressions that the table leaves out to what a process waits for by default, in a list of their own.

This record supersedes no decision. It extends the links of 0058 to attribute names and states the sensitivity rule of [0039](0039-processes-and-drivers.md) by the form of each name.
