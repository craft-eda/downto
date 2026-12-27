# 0068 • Types and package instances nested without bound

Context: a host that runs the tool in its own process needs every input to end in a result ([#300](https://github.com/craft-eda/downto/issues/300)), on the stack it gives, in time that follows the size of the input. Source from a generator can nest types and package instances as deep as it has declarations. A type is evaluated with the types of its elements, and what reads the evaluated type (to compare, print, lower or free it) recurses once per level. A package instance that waits for values of the hierarchy is elaborated with the instances its package declares, and so on for each of those.

Alternatives:

- Walk everything with explicit stacks. Evaluated types are read in many places, among them derived comparison and hashing, and a new one could reintroduce the recursion unnoticed.
- Grow the stack on demand. That needs a dependency with code for each platform, and moves the abort to the end of the memory.
- Stop when little stack is left. The result of a query would then depend on where it was first asked for, and the database keeps it.
- Limit the depth of declarations in the type stage. Typing keeps a type by name and does not nest, so a limit there would reject what is not a problem.
- A limit of its own for types and for package instances. Both bound the same resource, the stack, and a host that has more of it can raise both.

Decision:

- Evaluated types nest at most `max_nesting` record and array types, 512 by default. The limit is counted in the type, not on the stack, so a result does not depend on the order of evaluation. A type past it has no value (`limit`), with the warning DT0408 at the first one of a chain, and what depends on it has none.
- Package instances, each declared in the package of the one before, that wait for the hierarchy are elaborated up to the same depth. The count is that of the instances that wait. Past it the outermost has the warning DT0408, and those in it keep what static evaluation gives. Elaborating them, and following an instance through those around it, uses an explicit stack.
- A unit of the design lists what package instances declare up to that depth; past it the block has an unknown (DT0600), as past the limit on their number. Each declaration of the design holds its whole path, which makes the design of such a chain quadratic in its depth.
- `Session::set_max_nesting` sets the limit. The default fits a stack of 2 MiB in a release build. A host that raises it provides the stack.
- A chain of declarations of one declarative part, each naming the one before, has no limit: once evaluations nest eight deep, what the next declaration names is evaluated first, the earliest first, as [0052](0052-deep-expressions-and-arena-order.md) does for arenas and instances. Library units are bound and typed each after those it names, so a chain of types, subtypes or aliases through units does not nest either, in any order of the files. A declaration evaluated ahead reports what it does where it is first read, and nothing if it is only named, as in an operand that a short-circuit operator leaves out.
- Work is linear in the levels. The exports of a region, the report of dependency cycles, the constraints of types nested in each other and the name tables each compared or cleared something of the size of the whole source for each declaration. The hasher of [0029](0029-fast-hasher.md) rotates its result, because the names of a generated source differ in bits that the tables did not use.

Consequences:

- Instances of each shape at 2,000,000 records and 80,000 packages end on a stack of 8 MiB, with DT0408 where the limit applies.
- A type nested 513 deep or more, which had a value where the stack held it, has none unless the host raises the limit. The corpus has no new diagnostic.
- Names that lead through each of many package instances cost a step per instance.
- Limits: package instances of one declarative part, each with a type of the one before as the actual of a generic type, and context declarations that each refer to the one before, still recurse, in the type stage and in the index. The orders above are prepared for a report on the whole project, not for a question about one name before any report. A chain of generic packages with other actuals at each level is evaluated for each combination, which is quadratic. There is no budget for the work of a whole request.
- Supersedes the limit of [0060](0060-packages-in-package-instances.md) on instances that wait for the hierarchy.
- Revert path: the change alters no stored data, so reverting the commits restores the earlier behaviour.
