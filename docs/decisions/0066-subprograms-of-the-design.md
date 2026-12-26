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

What is not known to end needs a limit all the same: a declaration that has 256 callees in one place gets no more from calls within callees, which name the same general callee instead. An unknown was the alternative, and says less. Calls in processes always have their own shape, as the source has written each of them.

## Open index ranges

Where the argument has an index range only when the design runs, so has the parameter, and what the body makes of its range has bounds that are expressions. This extends the exception 0065 made for constants to parameters and results. The alternative, an unknown subtype, would take the types of most bodies away.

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
