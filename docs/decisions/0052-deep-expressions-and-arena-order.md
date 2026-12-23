# 0052 • Deep expressions and the order of arena evaluation

Context: Expression typing followed at most 120 levels of nesting and deferred anything deeper without a diagnostic, so a sum of about 120 operands, which the parser accepts flat, had no value and nothing said why. Typing, evaluation and lowering recursed once per operand of a left-deep chain, and the work of typing a chain grew faster than its length, as each operator intersected the conversion sets of all the operands below it. Separately, static evaluation computes one arena at a time, and an arena whose evaluation reads a constant of another arena, directly or through a function it calls, evaluates that arena inside its own evaluation. Package bodies whose functions call those of the next nested one evaluation per package on the native stack, which overflowed at about 750 packages.

Alternatives:

- Keep the depth limit and report deferral at it. A sum of a few hundred operands is ordinary generated code, and the standard sets no length after which such an expression stops being locally static (LRM 9.4.1, 9.4.2).
- Raise the limit only. Each level costs native stack, so a chain of 100,000 operands would still overflow, and the work would still grow faster than the chain.
- Evaluate every arena on demand with an explicit stack of suspended evaluations. Evaluation would need to be resumable at any read of another arena, which the direct evaluator, written as recursion over expressions, is not.
- Bound the nesting of arena evaluations and defer what lies beyond. Values the language defines would be lost silently, as with the depth limit.

Decision:

- A left-deep chain of binary operators is typed with an explicit stack: its candidate sets, opaque operands and per-type sums are computed deepest first, and checking walks the spine with the halves before and after the left operand kept on a stack. Conversion sets are persistent trees that share their parts, and two sets are met by walking both, so a chain is typed in work linear in its operands. Evaluation of chains of predefined operators, short-circuit operators included (LRM 9.2.1), and the lowering of expressions to the sequential form are iterative too. A concatenation whose left operand is not shared appends in place.
- The depth limit of typing is 512 levels, and a left-deep chain is one level, so an expression within the nesting limit of the parser (DT0104) is typed whole. A chain of attributes of prefixes keeps a limit of its own, 121 attributes, as before. An expression that typing still defers at its depth limit or candidate budget is reported by static evaluation as warning DT0418, once at the outermost such expression, as its value cannot be computed.
- When arena evaluations nest eight deep, the next arena is prepared before it is evaluated: the arenas that its names and the bodies of the subprograms it names can read, transitively, are evaluated first, deepest first, with an explicit stack (strongly connected components in Tarjan's order). An arena on a cycle of such reads, one that can reach an arena being evaluated or the prepared arena, and one that can reach such an arena keeps the order of the reads, so that what a cycle yields does not change. Each arena is prepared at most once per database and revision, which the database now identifies with a number of its own.

Consequences:

- Sums, conjunctions, disjunctions, short-circuited conjunctions and concatenations of 100,000 operands have their values on a stack of 2 MiB (`long_operator_chains_have_their_values`), as do expressions nested in 63 parentheses with an operator of each precedence at each level (`expressions_nested_to_the_limit_have_their_values`). One existing expectation changes: the 3,000-operand sum of `long_expressions_type_on_a_small_stack` is typed instead of deferred.
- Evaluation of 6,000 package bodies whose functions call the next three, read through deferred constants, runs on a stack of 2 MiB with executions linear in the packages (`package_bodies_read_through_calls_evaluate_on_a_small_stack`).
- The evaluation report no longer renders the per-expression lines of typing, which held the source text of every expression and so grew with the square of a chain's length; no command printed them.
- Instructions retired, release build, `xtask bench-child corpus`, before → after: `types` 17,034 M → 16,331 M (−4.1 %), `eval` 19,563 M → 18,893 M (−3.4 %), `elab` 33,697 M → 31,108 M (−7.7 %).
- Chains of user-defined operators are typed iteratively but evaluated by calls, one native frame per operator. The preparation of arenas follows names and called subprograms only; a read it does not foresee evaluates its arena in place, as before.

This record supersedes no decision.
