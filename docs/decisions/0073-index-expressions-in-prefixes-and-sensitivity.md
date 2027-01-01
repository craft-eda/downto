# 0073 • Index expressions in prefixes and the implicit sensitivity set

Context: LRM 10.2 builds the sensitivity set of `all`, of a concurrent statement, and of a wait statement without a sensitivity clause from the form of each name. An indexed name gives its longest static prefix and what the rule gives for all its index expressions. A selected name gives its longest static prefix alone, and a slice name that and the expressions of its own range. So `q <= mem(i).data;` waits for `mem` and not for `i`. A new value of `i` does not run the assignment, no combinational item has that effect, and the word stage refused it with `sensitivity` ([0061](0061-sensitivity-by-form-of-name-and-nested-signal-attributes.md), DT0713). The form is common in designs that are synthesized, and their authors mean a multiplexer. NVC 1.23.1 and GHDL 6.1.0 both run such statements on an event on `i`, in each form of the table below but for one: NVC does not follow a signal that a called function reads. Neither runs a statement again that reads only an attribute such as `mem(i).s'length`.

Alternatives:

- Keep the set of the text in both modes. It is exact, and refuses most memories and register files of records.
- Put the signals in the set without a mark. A consumer could then not tell what the text gives, and no diagnostic could say where a design depends on more.
- Let the word stage alone add them. The design would then describe a process that waits for less than the items assume, and a consumer of the design would see stale values where the items have none.
- Let strict mode change the set. The output of a stage does not depend on the mode ([0033](0033-strict-mode.md)), so that cached results stay correct.
- Report the signal in the default mode too. Each use of the form would have a warning, for a reading that all tools share.

Decision:

- By default a process also waits for what the rule gives for the index expressions that LRM 10.2 leaves out of a name of a signal:

| Name in an expression | The text gives | Also waited for |
|---|---|---|
| `mem(i).data`, an external name or an alias in the place of `mem` included | `mem` | `i` |
| `mem(i).s(3)`, `mem(i).s(j)`, `m(i)(j)`: indexed names | `mem` and each index, `i` among them | nothing |
| `mem(i).s(3 downto 0)`, `m(i)(j to 3)`: slice names | `mem`, and `j` of its own range | `i` |
| `mem(mem(i).k).data` | `mem` | `i` |
| `mem(idx(j)).data` | `mem` | `idx`, `j` |
| `f(mem(i).data)`, a procedure call with this actual, a conversion, an index of a target `q(mem(i).k)` | what it gives for the name in it | `i` |
| `mem(i).s'length`, another attribute of a value | `mem` | nothing: only the index range of the prefix is looked at, and all elements of an array have the same subtype |
| `m(i)'length` | `m`, `i`, as the prefix is an indexed name | nothing |
| `s'delayed(t)`, a signal | the longest static prefix of this name | nothing for `t`, which is static (LRM 16.2.4) |

- This holds wherever the rule is used: `process (all)` with the subprograms that it calls (LRM 11.3), concurrent procedure calls, assertions and signal assignments (LRM 11.4 to 11.6), actuals of ports that are expressions (LRM 6.5.6.3), and wait statements without a sensitivity clause, those with a condition. A sensitivity list or clause that the source writes is as written.
- The two are kept apart. The design has the set of the text in `sensitivity` and in `on` of a wait statement, and the others in a list `also` beside it. None of `also` is in the set of the text for another reason. The word stage waits for both. The elaboration dump prints `sensitivity mem; also i`.
- The form is a row of the strict table, DT0921, accepted by default. In strict mode each signal that is in `also` is an error, at its place or, where a called subprogram reads it, at the call. The design stays the same. A run with an error has no items, so the process is refused in strict mode, and DT0921 is the reason. No item ever assumes more than its mode allows.
- The three forms of 0061 stay in the set of the text. For them the list of LRM 10.2 has no item, while here it has one that says less.
- The format of the design becomes `downto-design 6`, as it has a new member of processes and of wait statements (DS-1). [0070](0070-protected-objects-and-access-values-of-the-design.md) takes the next version.

Consequences:

- A process that reads a record in an array by a signal is combinational, or a latch or a register with such a condition, without a change of the source.
- A consumer that simulates the design as the text has it takes `sensitivity` alone; one that follows common practice takes both lists.
- An event on `i` runs such a process by default. This can be seen where the process has another effect than its value, as a report, or an assignment that drops a pending transaction.
- A procedure call has only the actuals of mode `in` and `inout` in the set of `all` (LRM 11.3), so an index in an actual of mode `out` is in neither list.
- Limit: strict mode compares names by their form to find that the set has a signal already. Where one is a part with an index that is an operation or the name of a constant in one place and a literal in another, as `idx(0)` and `idx(zero)`, or is named through an alias, it can report a signal that the set has.
- The signals are looked for in strict mode only, so the default mode has no cost. The check is in the module of elaboration, which has the rule, and adds to the reports of evaluation.
- Limit: the check follows the calls of a process only if one of them leads to a read of this form. Then it follows all of them for each such process, as elaboration does for its set.
- Revert path: nothing is stored outside a session. Reverting the commit gives version 5 back.

This record supersedes the statement of 0061 that the signals in the index expressions of the prefix of a selected name or slice name are left out without a diagnostic, and nothing else of it.
