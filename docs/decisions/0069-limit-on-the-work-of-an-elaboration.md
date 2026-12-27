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
- A unit of work is a step of an interpreted call, an array element that evaluation creates, or a declaration, statement, generic, port, driver, generated block, package instance or part of a library package that is elaborated, and each package followed to find what a generic package denotes. An intrinsic counts the steps it is charged for the limit on steps.
- The rule for the count: it is that of the elaboration done from nothing. The elaboration of a design entity for one header keeps the units it took with its result, and the walk adds them for every instance, whether the result was computed now, for an equal instance or by an earlier request. What a session holds, the order of its requests and the edits before therefore change neither the result nor the diagnostic.
- The elaboration of one design entity stops by itself once it alone takes more than the whole limit, and what it found is dropped. A request does at most the work of the limit and that of one more design entity, at most the limit again. What reads an object of an instance below counts the work of that instance too, once.
- An instance whose units go past what is left is not elaborated, nor is any after it in the order of the hierarchy. The first has the error DT0471, the only one, at its statement. The instances before it are as without a limit. The design has an unknown binding, which cites the error, for each instance left out.
- Nothing is elaborated, with DT0471 at the name of the root, where the root itself is past the limit, or where the hierarchy has external names or uses library packages that wait for it. Such a hierarchy is walked until its names are bound, each walk counts, and before the last one a value can be missing without being unknown in the end.
- `ElabMetrics::work` gives the units an elaboration took, so a host can choose a limit from designs it knows: with that number as the limit the result is the same, and with one less it is not.

Consequences:

- Changing the limit elaborates again, as every design entity depends on it. An edit that changes only the number of steps of a call lowers the design entities that make it again.
- With a limit, an elaboration without end inside one design entity, such as that of [#301](https://github.com/craft-eda/downto/issues/301), ends with DT0471. Its memory grows with the limit, by about 2 KiB for each unit there.
- Not counted: parsing, name resolution, typing and static evaluation of the sources, which come before elaboration and also cover what the root does not use; there each evaluation has its limit on steps, so the work is bounded by that and the number of declarations. Nor is static evaluation of what an instance names that elaboration asks for, the expressions outside calls, which are bounded by the source for each declaration counted, the binding of external names, the text of the report, and what the design stage adds, which has the limits of DS-14 and lowers only what is elaborated.
- Adds the budget that the limits of [0068](0068-limit-on-nesting.md) leave open, for elaboration.
- Revert path: the change alters no stored data, so reverting the commits restores the earlier behaviour.
