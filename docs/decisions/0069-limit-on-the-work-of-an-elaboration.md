# 0069 • A limit on the work of one elaboration

Context: a host that runs the tool in its own process must be able to bound a request ([#300](https://github.com/craft-eda/downto/issues/300)). Each evaluation, the depth and the number of instances have limits, but they multiply: a million instances of a hundred constants, each with a call of ten million steps, are within all of them. The database keeps results, so what a request costs also depends on what the session did before.

Alternatives:

- A limit on time or memory. The result would depend on the machine.
- Count what the request does in fact. A second request, or one after an edit, would then get further than the first.
- Give each instance what the instances before it left. The limit would be an input of the elaboration of each design entity, so equal instances could no longer share one.
- Record with each elaborated design entity what it took, and add that up over the hierarchy.
- Count the stages before elaboration too. Their queries read each other in an order that depends on the question, and some are shared by all sessions of the process, so each would need a record of its own that says what belongs to it.

Decision:

- `Session::set_max_work` limits one elaboration, that of `Session::elab` or `Session::design`, and `--max-work` that of the two commands. There is no limit by default: no number separates a large design from one without end, and the other limits hold in any case.
- A unit of work is a step of an interpreted call, an array element that evaluation reads for an operator or creates, an element of a record value it converts, or a declaration, statement, generic, port, driver, generated block, package instance or part of a library package that is elaborated, and each package followed to find what a generic package denotes. Elements count before they are created, also outside calls: those of aggregates, literals, slices, conversions, the results of operators and the copy a variable holds. An intrinsic counts the steps it is charged for the limit on steps and the elements of its result. Where its body answers in its place, what it took stays counted.
- The rule for the count: it is that of the elaboration done from nothing. The elaboration of a design entity for one header keeps the units it took with its result, and the walk adds them for every instance, whether the result was computed now, for an equal instance or by an earlier request. What a session holds, the order of its requests and the edits before therefore change neither the result nor the diagnostic.
- The rule for the result: it is the whole one or none. Where the count passes the limit, nothing of the hierarchy is elaborated, the root has the error DT0471 at its name, once, and the design is empty. Diagnostics of the stages before elaboration stay. So a limit of at least the count gives the result without a limit, a smaller one gives nothing, and a larger limit never gives less. A part of the hierarchy would not have this property: a later walk can bind an external name, give a library package its value or find a fault in an instance that an earlier walk has passed, and where a walk ends depends on the limit.
- The limit never selects another way to evaluate. Units that it does not hold use it up, also where a cheaper way exists.
- `ElabMetrics::work` gives the count, so a host can choose a limit from designs it knows: it is the least limit that gives the result.
- The elaboration of one design entity stops by itself once it alone passes the whole limit, and what it found is dropped. What reads an object of an instance below counts the work of that instance too, once, and stops where it passes the limit. While it waits for that instance both are under way, each with the whole limit. The units executed to find a limit passed are therefore not the limit but at most (*n* + 1) times it, where *n* is the number of instances on the longest path of the hierarchy, at most one more than the limit on depth: one limit for each that waits for the next, and one for the walk. Only a chain of external names that each read into the instance below comes near that; a hierarchy without external names takes at most twice the limit.

Consequences:

- Changing the limit elaborates again, as every design entity depends on it. An edit that changes only the number of steps of a call lowers the design entities that make it again.
- With a limit, an elaboration that would take too long inside one design entity ends with DT0471. A package that leads back to itself through an instance of the package around it ([#301](https://github.com/craft-eda/downto/issues/301)) needs no limit: it ends with its own errors. The memory of an elaboration that reaches the limit grows with it, by about 2 KiB for each unit there. Arrays that evaluation keeps take memory in proportion to the units.
- An instance that is read through *d* levels counts in each of them, so the count can be above the work that is done.
- An operator reads its operands anew, so a chain of concatenations counts with the square of its length.
- Not counted, and open in [#300](https://github.com/craft-eda/downto/issues/300): parsing, name resolution and typing; static evaluation, that of the sources before elaboration and that of what an instance names and elaboration asks for, where each call has its limit on steps and elements but neither the number of calls nor the arrays made outside them have one; scalar operations outside calls, so that one expression of very many operands is one declaration; the binding of external names and the drivers of the whole hierarchy; the text of the report; and what the design stage adds, which has the limits of DS-14.
- Adds the budget that the limits of [0068](0068-limit-on-nesting.md) leave open, for elaboration.
- Revert path: the change alters no stored data, so reverting the commits restores the earlier behaviour.
