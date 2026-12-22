# 0038 • Parenthesised aggregates, parameter defaults and cycles through incomplete types

Context: several checks of aggregates looked at the expression in a place and asked whether it was an aggregate. An aggregate enclosed in parentheses is a parenthesised expression, so those checks skipped it. An aggregate with `others` in parentheses then took no index range from anywhere and was reported by nothing in the default mode. A parenthesised aggregate as the target of an assignment or as the actual of a variable or signal parameter was accepted. A subaggregate in parentheses was deferred by typing. Three further places had no `others` check at all: the message of an assertion or report statement, the generic map of a package or subprogram instantiation, and the default of a subprogram parameter. Separately, the static classification of declarations recursed without a guard into a type defined through itself by way of an incomplete type, and overflowed the stack.

Alternatives:

- Look through parentheses at each check separately. Each new check would have to repeat it, and the reported misses show that some did not.
- Treat a parenthesised aggregate as an aggregate everywhere, also as a target and as a subaggregate. LRM 9.3.3.1 and 10.5.2.1 give the target and the subaggregate the syntax of an aggregate or a name, and a parenthesised expression is neither.
- Make a parenthesised subaggregate an error in both modes. Designs write a string literal in parentheses as the row of a two-dimensional constant, and a common reading accepts it.
- Bound the depth of the static classification. Any bound low enough to stop the overflow would also stop legal deep chains, which classify iteratively today.

Decision:

- One predicate, whether an expression is an aggregate once all enclosing parentheses are removed, guards every check of the `others` contexts of LRM 9.3.3.3. Each check then looks at the aggregate itself, so an aggregate with `others` in parentheses where the context gives no fully constrained subtype is DT0319 in both modes. Where the context does give one, the parenthesised form stays the deviation DT0906.
- An assertion or report message, which is of type STRING and in no context of the list, gives an aggregate with `others` no index range (DT0319; LRM 10.3, 10.4).
- The actual of a generic constant in a package or subprogram instantiation is checked against the formal's declared subtype as LRM 9.3.3.3 a asks, when that subtype is not a generic type.
- The default of a subprogram parameter of a subtype that is not fully constrained gives an aggregate with `others` no index range under any reading, so it is DT0319. The copy in a subprogram body that completes a declaration is reported at the declaration only (LRM 4.10). A fully constrained parameter subtype stays accepted in both modes, as 0033 records.
- An aggregate in parentheses is no target (DT0335) and no actual of a variable or signal parameter (DT0341).
- A subaggregate, or a string or bit string literal in its place, in parentheses is typed as if the parentheses were absent, and is the deviation DT0909 of the strict mode table. The row takes the next code not reserved by another open change.
- A declaration that its own static classification reaches again before it ends is classified `unknown`, and so is an attribute whose prefix is such a type or subtype, so the cycle ends at its first repeated declaration and nothing beyond the typing diagnostic of the incomplete type (DT0306) is reported.

Consequences:

- The fixtures of `exprs`, `eval/strict` and `static` give each new diagnostic a positive and a negative case. The strict tests now run the static report on every lit fixture, with no exception.
- An `others` aggregate in parentheses with a fully constrained context in a place no check covers, as the default of a fully constrained subprogram parameter, keeps the DT0906 label in strict mode.
- The table of strict mode is contiguous only once the code before DT0909 is taken.
- Revert path: the change adds diagnostics and one row and alters no stored data, so reverting the commit restores the earlier behaviour.
- This record supersedes the last sentence of the DT0906 row of [0033](0033-strict-mode.md), on a parenthesised subaggregate, and its consequence that one lit fixture skips the static report.
