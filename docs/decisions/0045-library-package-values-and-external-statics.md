# 0045 • Values of library packages and the class of external names

Context: [0043](0043-external-names.md) binds external names at elaboration, but three places left the value of a bound name out. A library package was not elaborated with the hierarchy, so a constant of it that reads an external name had no value where the hierarchy reads it. A package body was not elaborated, so its names were bound only where elaboration called a subprogram that holds them. A package instance declared in a block was evaluated apart from the hierarchy, so an actual that reads an external name left its objects without a value. Separately, typing classifies an external name as `unknown`, so a generate range, condition or choice that reads one was never judged against LRM 9.4.3, which lists no external name among the globally static primaries.

Alternatives:

- Evaluate library packages again inside each query that reads them. Every design entity that uses a package would elaborate it, and the work would grow with the users of each package.
- Give a library package the values of the first walk only. A chain of packages, each reading the one before, would need a walk per link.
- Classify an external constant name as globally static, by its object. The static classes would then depend on elaboration, which typing does not see, and the classes the other actions print would change.
- Report an external name in a static place as DT0386 in every mode. Generate statements that read a constant of another instance are common in testbenches and accepted by NVC, so the default mode keeps them.

Decision:

- Library packages. The walk lists the library packages that the hierarchy uses and that hold an external name in their declaration or body, or that depend on one that does, in the order of their dependencies. Each is elaborated once per walk, its declaration and then its body (14.2, 14.4.2.9), with the values of the packages before it. A declaration whose static value waited for an object, a deferred constant or an instance takes the value elaboration gives it, and the values reach every header and block of the walk through one shared map, hashed once, so a header compares them in constant time. The map is kept from one walk to the next while it does not change.
- Package bodies. A name in a package body is bound as a name of its package: read during elaboration it has the value of its object, and in a subprogram that elaboration does not call a fault of it is the warning DT0467.
- Deferred constants. At elaboration a deferred constant of a library package has the value of its full declaration in the package body (4.8, 14.2), which the body elaborated before any block that uses the package. The same holds for an external name whose package pathname denotes a deferred constant (8.7). Typing and the static values keep the deferred constant without a value, as before.
- Package instances in blocks. A package instance declared in a block, a generate statement included, whose actuals were left to elaboration, as one that reads an external name, a generic or a generate parameter, is elaborated with the values its actuals have there (14.4.2.9). The other formals keep their static values. A fault of an actual is reported at the instantiation, with a note at the place in the package.
- External names in static places. A strict-only reading classifies an external constant name as `none`. Where an expression must be static or globally static (an interface default, the range of a for generate, the condition of an if generate, the expression and choices of a case generate, 6.5.2, 11.8) and its class is `unknown` only through an external constant name, directly or through an alias, a constant or a subtype that reads one, that is the deviation DT0912 of the strict mode table ([0033](0033-strict-mode.md)): accepted by default, an error under `--strict`. A constant declared with a globally static subtype, an alias of one and an attribute value of a signal or constant prefix are globally static whatever their initial values read (9.4.3 e, f, k), and are not reported.

Consequences:

- The static classes, types, typed expressions and static values that `types`, `exprs`, `static` and `eval` print are unchanged.
- The work of library packages is linear in their number along a chain of packages, each reading the one before (`library_package_value_work_is_linear`): 50, 100 and 200 packages take 621, 1,221 and 2,421 elaboration steps.
- Elaborating every corpus top takes 39.94 billion instructions, against 39.73 billion on the revision before (+0.5%, median of three); typing and evaluation change by less than 0.7%. Five corpus tops show values that were unknown before, from deferred constants and package instances in blocks, and their facts agree with NVC and GHDL wherever the tools report them.
- A package instance that is itself a library unit is not elaborated with the values of external names, and neither is a deferred constant of a package declared in a block.
- External signal and variable names in static places, and external names where a locally static expression is required, as a case statement choice, stay `unknown` and are not reported in either mode.
- Supersedes in part the consequence of [0043](0043-external-names.md) that leaves the names of package bodies unbound and the values of package instances and library package constants unknown.

Readings where the text is open:

- An external name as a static primary. No item of 9.4.2 or 9.4.3 names an external name, so read literally a generate range that reads one is not static; its object is fixed at elaboration, before the generate statement is elaborated. downto accepts it by default and reports DT0912 under `--strict`.
- A deferred constant read at elaboration. 4.8 gives a deferred constant the value of its full declaration, and 14.2 elaborates a package body before the blocks that depend on it; downto gives the read that value at elaboration, while typing, which sees no elaboration, keeps it unknown.
- The actuals of a package instance in a block. 14.4.2.9 elaborates the instance where it is declared, so its actuals take the values they have there, including a generate parameter; downto elaborates the instance there whenever an actual was left to elaboration.
