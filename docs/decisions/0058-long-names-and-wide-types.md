# 0058 • Long names, wide types and large overload sets

Context: A name can have a name as its prefix, and that one another (LRM 8.1), without parentheses, so the parser's nesting limit does not bound such a chain. Typing followed at most 120 indexed names, slices, calls of results and selected names, and the values of longer ones were deferred with DT0418 ([0052](0052-deep-expressions-and-arena-order.md)). Typing and classifying a chain of dereferences and record elements took work that grew with the square of its length, as did the listing of `downto exprs`, which printed the text of every prefix. Typing also grew faster than linearly in the literals of an enumeration type, in the types of a package and in the overloads of a name, because lists of a type were copied with it and declarations were compared pairwise. A type mismatch listed one related site for each type the expression could have, and did not say which instance of a generic package a type came from.

Alternatives:

- Keep the limit and report it. The standard sets no length after which a name stops being a name, or stops being locally static (LRM 8.1, 9.4.2), and generated code writes long selected names.
- Raise the limit. Each link costs native stack in every stage, so a long enough chain would still overflow it.
- Print only the ranges of nested expressions, or only the outermost expressions. Every listing of an ordinary design would change, and lose what makes it readable.
- Cut every text at a fixed length. Listings of ordinary designs hold long texts, as those of calls and aggregates, which would change too.
- List a related site for every type of a mismatch. The message names four of them at most, so the others refer to nothing the reader sees.

Decision:

- A chain of names is one level of nesting. Its links are typed deepest first: the candidate sets, unknown operands and per-type sums of each link are computed before those of the next, and checking keeps the halves before and after the prefix on a stack. Evaluation, the lowering of targets, the places of variables and signals, static classification, the sensitivity of processes (LRM 10.2, 11.3) and the rules that ask which object a name denotes walk a chain the same way or in a loop, and what is at the root of a name is found once for all its prefixes. The parser, which reads ahead to tell the prefix of a type attribute in a type mark from a constraint (LRM 6.3, 8.6), does so once for the whole prefix. Attribute names of a chain of subtypes keep their own limit of 121, and the 512 levels of 0052 stand for nesting of any other kind.
- The members of a type, the lists of enumeration literals, record elements and index subtypes, are shared rather than copied with the type, and the types a declaration brings are indexed. Candidate types and callees are compared one by one while they are few, and through an index when there are 16 or more. The order of candidates, and so every choice and message, is that of the declarations, as before.
- In the listings of `downto exprs` and `downto static`, the text of an expression that 64 or more expressions enclose is cut after 40 characters. The range stays exact, and nothing else is cut. The line that shows the conversion of a condition is no expression and is not counted.
- DT0302 has related sites for the types its message names: the required type, and of the expression all types up to four, or the first three of more. A type declared by an instance of a generic package has two sites, its declaration in the generic package and the package instance, as each instance declares types of its own (LRM 4.9).

Consequences:

- A name of 100,000 slices, indexed names, selected names or dereferences has its value and its static class on a stack of 2 MiB, in work linear in its links (`postfix_chains_run_on_a_small_stack`, `chains_through_access_values_have_their_values`, `long_chains_have_the_static_class_of_short_ones`), and stands wherever a name of an object may (`long_names_of_objects_work_in_every_place`), whatever object, call or attribute is at its root (`sensitivity_is_linear_in_the_links_of_a_name`). The types dump shows an alias of such a slice with what the object gives its elements (`the_object_of_a_slice_alias_is_found_through_a_long_name`). DT0418 no longer names a limit on such chains.
- The work of typing is linear in the overloads of a name, the literals of an enumeration type and the record types of a package (`typing_is_linear_in_the_overloads_of_a_name`, `typing_is_linear_in_the_types_and_literals_of_a_package`), and a mismatch of many candidate types costs work linear in them with few sites (`a_mismatch_of_many_candidates_names_few_sites`).
- The listing of a chain grows linearly with its length (`the_report_of_a_chain_grows_with_its_length`).
- A name of any length still counts its evaluation against the budget of steps and elements where it calls subprograms.

This record supersedes the limit of 120 links in a chain of names that [0052](0052-deep-expressions-and-arena-order.md) kept, and nothing else of it.
