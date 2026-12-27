# 0066 • Subprograms of the design

Context: [0065](0065-processes-and-statements-of-the-design.md) gave the design its processes and sequential statements. A call of a subprogram the source declares had an unknown callee, and `subprograms` was pending. This record covers their bodies. DS-10 already had one callee per call shape and the member `within`; what follows is what it left open.

## What a callee is

A subprogram means something else in each place that elaborates its declaration, because its body can read what differs there (LRM 14.4.2, 14.5.3). Alternatives:

- One callee per declaration. Its subtypes would hold for no generate block or package instance in particular.
- One per call, or the body copied into the call. That has no end for a recursion (LRM 4.2.1), and a chain of functions that each call the next one twice doubles at every step.
- One per declaration, place and call shape.

Decision: the third. The place is a block, a process or another callee of the unit. A callee declared in a callee belongs to one shape of that, whose parameters it can read. A package has no place in the unit: its instances have declarations of their own (LRM 4.9).

The number of a callee is given at its first call, and its body is lowered after the statements of the place that declares it. A recursive call then finds the number, and no depth of calls reaches the stack of the thread.

## What the call gives

The subtypes of parameters whose declarations leave an index range open come from the call (LRM 4.2.2.1, 5.3.2.2). For the value of an argument the alternatives were:

- Never. `(size - 1 downto 0)` with a parameter `size` would never have a static width, though each call gives one.
- Always, where elaboration knows it. A table read with 256 literals would have 256 callees with equal bodies.
- Where the body needs it for the subtype of a declaration or for how often a loop runs, directly, through a constant, or by handing it on to a callee that does.
- The same, and for the bounds of slices and aggregates too.

Decision: the third. A slice has bounds that a consumer evaluates like an index, and nothing is declared with its width. The parameters that count are found once for each body, over the graph of calls, before any call is lowered.

## Recursion over sizes

A function that calls itself with half of its argument has a callee for each size, which ends where a condition on the length does. The call behind that condition is still in the text for the last size. Lowering it with its own shape would go on to null arrays, and for a recursion over a number it would not end. Alternatives: an unknown; leaving the branch out, which hides source that a consumer may want to report; or the callee that takes nothing from the call. Decision: the third. That callee is true for every call. Only a call that is known never to run gets it, so nothing that runs loses its width.

What is not known to end needs a limit all the same. Beyond it a call within a callee names the same general callee. An unknown was the alternative, and says less. Calls in processes always have their own shape, as the source has written each of them.

What the limit counts matters, because a callee is a place for the subprograms declared in it. Alternatives:

- 256 callees for each declaration in one place. Three functions declared in each other that all call themselves have 256³.
- One number for the whole unit. A function that does not end would then take the shapes away from others that do, and which ones depends on the order of the calls.
- One number for a subprogram with all that are declared in it, in proportion to how many these are.

Decision: the third. A callee costs one for itself and one for each subprogram declared in it, since each of those can need a general callee there. The total is then linear in the number of subprograms, however deep they stand in each other, and nothing outside the family is affected.

An argument can grow as well: `f(s & s)` doubles its value each time, and 256 callees are far too many for that. A value with more than 4,096 elements, those of its elements counted, is no part of a call shape.

## Bounds of the subtypes of a body

A body can declare a subtype or an alias with a range that reads a variable, a signal or an impure function, and change the variable later. The range is that of the declaration (LRM 6.6.2, 14.4.2.4, 14.4.2.6). Alternatives:

- The expression in the entry of the subtype, to be evaluated when the declaration is. The entry is named from many statements, and nothing in it says when that is.
- An unknown subtype. That is honest, and gives up a body for one alias.
- A statement at the start of the body that assigns the bound to a variable. The order against the initial values of the local objects, which can call functions with side effects, would be lost.
- A local object, in its place among the others, that has the expression as its initial value.

Decision: the fourth, with a kind of its own, `bound`, as no source declares it. An expression that cannot change stays in the entry, so the usual `x'length - 1` needs no object. The same holds for the attribute RANGE of a value that is no object, where the bound is the whole value.

The subtype of a parameter is elaborated at each call (LRM 14.6), so its bounds belong to the callee. A process elaborates its declarations once, before anything runs, and has no such object: a subtype there that reads a variable is unknown.

## Open index ranges

Where the argument has an index range only when the design runs, so has the parameter, and what the body makes of its range has bounds that are expressions. This extends the exception 0065 made for constants to parameters and results. The alternative, an unknown subtype, would take the types of most bodies away.

## Instances in subprograms of instances

A subprogram of a package instance can declare a generic package, or an instance of one that stands beside it (LRM 4.3). So can the declaration and the body of a package (LRM 4.7, 4.8). The body of the inner instance reads what is declared around its uninstantiated package, and that is of the outer instance (LRM 4.9). Alternatives: an unknown callee, or the substitutions of all instances around the callee, the inner one first. Decision: the second, for every instance in an instance. Typing does not relate the body of a package to its declaration there, so the substitution of an instance is made of those of the instances around it and not taken from typing. What a generic map names is seen from the instance that has the map. It gives each name its declaration and each type its base. Evaluation follows the same chain: the instance that holds the subprogram is known in its body, and an uninstantiated package named in an instance is the one of the innermost instance around whose package declares it. So a value or subtype that the inner instance makes of outer generics is that of the outer instance. What an instance within the inner one makes of the constants and subtypes of the subprogram itself depends on the call, and is unknown (DS-12). An instance of a package in a subprogram of another instance of it has no end, so its subprograms are unknown callees, and what it makes of the generics around it is unknown. As a safeguard, an object, type or callee is an unknown, never a reference, where any package on the way to its declaration is uninstantiated. Asking about the outermost package alone is not enough: a generic package in an instance is uninstantiated too. A test generates packages in each other in every such place and checks what the design names, with every value and bound. Another makes random ones, in an entity with two sets of generics, and compares the design with an interpreter of its own.

## What a generic denotes

A call of a generic subprogram names the callee or operation of what the generic denotes, with the names and defaults of the generic (LRM 6.5.4, 9.3.4, note 2). Where a design entity around the unit declares that, the body reads objects of another unit. Alternatives: give the unit entries for the objects of the other one, which is a form the format does not have; or an unknown callee. Decision: the unknown, until a slice adds the form. An entity that instantiates itself declares the same subprogram as the one around it, with other constants. The two are told apart, so the inner one is never taken for the outer.

## Not lowered

- **Methods of protected types.** No table holds the private variables of a protected object.
- **Instances of generic subprograms** (LRM 4.4), which are out of the scope of the design stage for now.
- **Access values** in a body, which are unknown in processes too.

The callee, or the part of the body, is unknown with a DT0600. The rest of the body is there.

A subprogram of STD.TEXTIO or STD.ENV is a callee with its attribute FOREIGN in place of statements (LRM 20.1), as any other subprogram with that attribute. Those of the bundled IEEE packages stay operations (DS-11).

## Consequences

- The version of the format is 5: a parameter and what is declared from it can have an open index range or dynamic bounds where 4 said that no object but a constant has. That callees are known would not have raised it.
- `subprograms` leaves the list of pending parts. Pending are the `attributes`.
- A consumer that finds a parameter with a value reads it as a constant of that callee. The argument is still in the call.
- Revert path: nothing is stored outside a session. Reverting the commit gives version 4 back; a consumer pinned to a revision with version 5 keeps that revision.
