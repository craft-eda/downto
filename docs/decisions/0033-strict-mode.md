# 0033 • Strict mode and the deviation table

Context: downto accepts a few forms that the literal text of IEEE 1076-2008 excludes. Each was accepted on purpose, because designs use the form and a literal reading would reject them. Decisions [0020](0020-aggregate-typing.md) and [0027](0027-protected-access-and-staticness.md) recorded some of them as deliberate deviations or as disputed readings. Others were accepted silently. A user who wants code that the text admits had no way to find these forms, and the specification had no single list of them.

Alternatives:

- Reject every such form. Designs of the corpus use two of them hundreds of times, so the corpus would not analyse without diagnostics.
- Accept every such form silently and keep the list in prose. Nothing would then check that the list is complete or that the code follows it.
- Compute each stage twice, once per mode. The mode would then reach every query, so switching it would recompute the whole analysis, and the facts of the two modes could drift apart.
- Report the forms as warnings in both modes. A warning on every use of a common idiom would hide the warnings that matter.

Decision:

- One table in the specification (DT-06, strict mode boundary) lists every deviation. Each row gives the construct, the clause, the behaviour by default (accepted silently, or a warning), the behaviour in strict mode (an error with the row's code) and a fixture. The codes from DT0900 are reserved for the rows, one code per row. `base::strict::TABLE` holds the same rows.
- The analysing actions of the command line take `--strict`, and the library takes `Session::set_strict`. The mode is a field of the project input of the query database.
- Every stage reports the place of a deviation with the row's code whatever the mode, and never changes a fact because of it. The reports give each such diagnostic the severity of the session's mode, or drop it where the row accepts the form silently. The only work that strict mode adds is the literal static class that DT0903 needs: a separate query, which the report calls only in strict mode.
- Strict mode therefore only adds diagnostics, or raises a warning of the table to an error. Resolutions, types, static classes and values are the same in both modes. Switching the mode recomputes no resolution, typing, staticness or evaluation query.
- Rows, each from the text of the clause it cites:
  - DT0900: an aggregate given by position, or as the value of a single discrete range choice, in an aggregate of a one-dimensional array of composites. Its type comes from the context alone (LRM 9.3.3.1). In that place both the element type and the type of the aggregate are allowed (LRM 9.3.3.3), and two interpretations make the occurrence illegal (LRM 12.5). It is typed as an element.
  - DT0901: an aggregate with `others` as the value of an element association of another aggregate. The list of contexts in LRM 9.3.3.3 is exhaustive, and its last item covers only subaggregates, which exist only for arrays of more than one dimension.
  - DT0902: a default expression of an interface object that is not static. The syntax of LRM 6.5.2 names a `static_expression`, and the italic prefix carries meaning (LRM 1.3.2); LRM 9.4.3 agrees. It is a warning by default, as a common idiom uses it and the text leaves it to the syntax alone. In both modes the default is typed and evaluated as usual, because the mode may not change a value.
  - DT0903: a qualified expression or a conversion with a type mark that is not fully constrained, where a static or locally static expression is required. LRM 9.4.2 i and j and LRM 9.4.3 n and o ask for a static subtype, and an array subtype that is not fully constrained is not static. By default such an expression takes the class of its operand.
  - DT0904: an attribute specification for a port or generic of an entity in the declarative part of an architecture of that entity. By LRM 7.2, a specification for an interface object of a design unit stands in the declarative part of that unit itself, and an architecture is a separate design unit (LRM 7.1). By default it decorates the port or generic for uses within that architecture. It is the only value of its attribute for the interface object: a value that the entity also gives, by name or by `others` or `all` of the class, is DT0331 in both modes (LRM 7.2). `others` and `all` in the architecture cover only what the architecture declares. Every other placement outside the entity stays an error in both modes.
  - DT0905: the reserved word `pure` in only one of a function declaration and its body. LRM 4.3 requires lexical conformance, and LRM 4.10 allows only two variations, neither of which covers `pure`.
  - DT0906: an array aggregate with `others` enclosed in parentheses, at any depth, where the aggregate itself would determine its index range. Each item of LRM 9.3.3.3 names the aggregate as the actual, the default, the result, the assigned value, the initial value, the attribute value, the operand of a qualified expression or the case choice; a parenthesised expression around it is none of these, and the only parenthesised form the list admits is a case expression of item j. In `T'((others => v))` the parentheses belong to the qualified expression, so its operand is the aggregate (item i). By default the aggregate is typed as if the parentheses were absent. As an element of another aggregate it is DT0901 alone. A parenthesised subaggregate of a multidimensional aggregate is deferred by typing, so it is not reported.
  - DT0907: a call into the body of a subprogram instance or package instance declared immediately in a package, made while that package or its body is elaborated. LRM 4.4 and 4.9 place the body of such an instance at the end of the package body, explicit or implicit, LRM 14.4.2.2 and 14.4.2.9 elaborate it there, and LRM 14.4.2.1 makes a call before the elaboration of the body it runs an error. By default the call is evaluated as written, as for an instance declared in a package body, an architecture or a block, whose body follows the instantiation. A call of an ordinary subprogram whose body is in the package body stays DT0413 in both modes.
- Forms on which the text is open stay out of the table and are accepted in both modes:
  - an aggregate with `others` as the default of a subprogram parameter, since LRM 9.3.4 and 10.7 make the default specify the actual;
  - positional generic actuals after an interface type. LRM 6.5.7.1 counts positions by interface element, and the implicit `"="` and `"/="` of LRM 6.5.3 are declared in the interface list without being elements of its syntax.
- A default expression that LRM 6.5.2 forbids (DT0389) is not evaluated. A call that leaves such a formal without an actual is deferred without a further diagnostic.
- A reject case whose defect is a row carries `strict` in its manifest, and the stage gates analyse it in strict mode.

Consequences:

- The tests in `tests/strict.rs` analyse every lit fixture, corpus design and reject case and twin, and the bundled libraries, in both modes. They require equal facts, require every default diagnostic to appear in strict mode, and allow strict mode to add only errors of the table. They also check that switching the mode recomputes none of the analysis queries. One lit fixture skips the static report in both modes, because that report overflows the stack on it.
- The corpus and the bundled libraries keep no diagnostic in the default mode. In strict mode, the corpus has diagnostics of DT0900 and DT0901 only, and the bundled libraries have none.
- A new deviation found later is added as a row with the next free code and its fixtures. The table needs no other decision.
- DT0386 does not cover interface defaults. DT0331 does not cover the placement of a port or generic specified in an architecture of its entity.
- This record supersedes the deliberate deviations of 0020, for its first two forms, and the two disputed readings of 0027.

Superseded in part by [0038](0038-parenthesised-aggregates.md): a parenthesised subaggregate is row DT0909, and the static report runs on every lit fixture.
