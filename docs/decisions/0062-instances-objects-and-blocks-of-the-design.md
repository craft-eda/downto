# 0062 • Instances, objects and blocks of the design

Context: [0059](0059-typed-design-for-consumers.md) fixed the data model of the `design` stage and emitted the root with its generics and ports. Below the root, elaboration gives a printable report: a unit there has no list of what its declarations are in types, which subprogram a generic subprogram denotes, or which component an instance names. 0059 left two questions to this slice: how a unit refers to the actual of a generic subprogram, and where its subtypes get the declarations of an actual type from.

## Where the data comes from

Alternatives:

- Elaborate again in the design stage. It would be independent of elaboration, and could disagree with it. It would double the cost.
- Lower from what elaboration prints. Text has no identity.
- Have elaboration keep what it computes: the values of each declarative part, the subtypes and subprograms generics denote, and the component of each instance. The design stage makes the environment of a block from this again where it needs a value elaboration has no use for, such as the default of a connected port.

Decision: the third. The records are part of the result of the query for a block, are compared with it, and hold no database value that would keep an unchanged block from being reused. `elab` prints what it did.

## Generic types and subprograms

Alternatives for a subtype made of a generic type:

- Name the generic type in the tables of the unit and leave the substitution to the consumer. The text of the unit is then the same for every actual, but each consumer has to know LRM 6.5.3 and 14.3.3.3, and two subtypes that are one type look different.
- Name the declaration of the actual. The header of an instance has the evaluated subtype alone, so it must also carry how typing names it.

Decision: the second. A header carries, for each generic type, the subtype indication of its actual with the generic types that are visible where that is written. A generic type handed on from header to header is replaced by what it denotes at once, so a deep hierarchy does not build chains. The generic types and subprograms of a generic package are resolved in the same way, in the scope of the map that names its actual, as they are written there.

Alternatives for a generic subprogram:

- An entry of the table of subprograms. An entry there is a subprogram for one call shape (DS-10), and a generic map calls nothing.
- The generic subprogram itself, with a call going through it. A consumer would follow it, and equal units would still need the actual to differ.
- The declaration it denotes, or the predefined operation with its type.

Decision: the third, `SubprogramActual`. A declaration of the design entity around the unit is named by the path to it. A call through the generic subprogram becomes a call of what it denotes, so nothing published here changes with it.

## Which instances share a unit

The path to a subprogram of a design entity does not say in which instance of that entity it lies, and its body can read what differs between two: a generic, a constant made of one, a generate parameter. A generic package and a resolution function have the same property. Alternatives:

- Share the unit, and let the slice that emits bodies (DS-10) tell the callees apart. The units it would have to split are published by then, and a consumer that keeps results by unit has taken them for one.
- Look into the body, and share where it reads nothing that differs. The answer then depends on a text far from the instance, and an edit there changes the shape of the design.
- Share within one elaboration of the block that declares it.

Decision: the third. A unit is told apart by its content and, where a generic denotes such a declaration, by the block it is declared in within the unit around. One that was handed down through further instances ties the unit to the instance around it as a whole, which is itself tied. The cost is a copy of a unit for each elaboration of the block, in designs that pass local subprograms or package instances; designs that pass those of libraries, or none, share as before.

An instance that leaves a generic or port unknown is in the same position: `unknown` is equal to `unknown` as data, and says nothing about the two values. Alternatives were to share, with the reason of the first instance, which attributes the error of one instance to another; to list all reasons, which makes the size of a unit depend on the number of its instances; and to keep the units apart. Decision: the last, also where a component declaration leaves the value unknown, as its interface is elaborated with each instance and can read what differs. Only designs with an error or a limit of evaluation have such units, and at most one for each instance.

## Packages of a design entity

The objects of a package declared in an architecture are objects of the unit, in the table of the others, with the package as a member. A nested table per package would mirror the source, but a reference to an object would then need a path in place of an index.

A generic package denotes a library instance or an instance of a design entity. Naming the second by its declaration would be wrong where its values differ between the instances of that entity, and right where its generic map reads nothing of them. Elaboration already tells these apart ([0055](0055-packages-in-the-hierarchy.md)), and the unit follows it: `Library` for a declaration that is the same everywhere, `Local` with the generics for any other.

## What is not elaborated

Alternatives for an instance, block or generate statement that elaboration stopped at: leave it out with a diagnostic, or keep it. A consumer that reads tables and not diagnostics would take the first for a complete design. Decision: it is kept, with an unknown binding (`Binding::Unknown`) or as an unknown block (`RegionKind::Unknown`), and cites the error or the limit. The rest of a generate statement behind the limit on instances is one such block: one per value would be as many as the limit forbids.

## Associations

- A connection leads from the port of the unit to the actual in the architecture. The port map of a binding and that of the instance are composed, so a consumer sees one association per port and the component as information only.
- The name of an object is a tree of index, slice and element over an entry. An alias is resolved to what it names, with a conversion where its index ranges differ: a table of aliases would be one more thing to resolve, and an alias declares no object (LRM 6.6.2).
- A constant of a composite type stays a name, and any other static actual is its value in the subtype of the port.
- A black box keeps the component as its interface. Its generics are not objects of the unit, since nothing in the unit can read them, so they have a form of their own, `BlackBoxGenericKind`.

An expression that is neither a name nor a value needs the lowering of expressions, which arrives with the statements. Until then it is unknown with a warning, not left to a pending part alone: a consumer finds it where it is.

## Package instances without number

A package that holds two instances of another, which holds two of a third, has as many instances as two to the power of the steps. Elaboration takes each different one once, but each has objects of its own, which the unit lists (DS-5). Alternatives: list all, whatever memory it takes; list only the objects something names, which hides declared signals and depends on statements; or list those of the first 65,536 instances, with an unknown in the block for the rest. Decision: the third, the number elaboration allows for instances that wait for the hierarchy ([0060](0060-packages-in-package-instances.md)). `Region::undeclared` holds the unknown.

## Reasons

What a unit lacks can be given wrongly far above it. The stage looks for the error at the actual, at the default of the component, in the map, in the binding, and at the statement, and carries what it finds down the hierarchy, so each unit cites the error and none adds a warning. Elaboration reports the errors of an instance with its path, so the search takes only those of the instance, block or statement in question.

An error close by is not a reason. Alternatives for something without a reason of its own: cite any error of the same statement, which reads well when there is one fault and is wrong when there are two; or look only where the value comes from, and give a DT0600 warning when nothing is there. Decision: the second. What says that evaluation stopped (`Stop`) tells which errors can be the reason. For what typing rejects or evaluation finds wrong it is any in what the value depends on, and one in the map around an actual where typing has no type for it. A stop at what the tool does not do is ambiguous: `x'range` of a scalar stops evaluation as an attribute that is legal and not evaluated does. Alternatives were to cite any error on the way, which blames the fault of a signal's value for a user-defined attribute of the signal; to cite none, which hides the error of the attribute name; or to have evaluation return the place it stopped at, which costs every evaluation for the few with an error. Decision: only an error within a construct of the kind that stops evaluation in this way, in the texts evaluation reads, or behind a generic that is not given.

The search follows names from declaration to declaration, and each constant of a chain asks what the one before it asked. Answers are kept for each unit with the kind of stop, so the work is linear in the declarations. The object of an external name is not followed: elaboration has bound it, and the search has the source alone. What reads one that has no value because of an error has a DT0600, which says that it is not known but not why

A call into a package instance whose subprograms need the block that declares it stops with DT0470. That is a limit of the tool with a warning of its own, so an error elsewhere on the way is not its reason. Neither is one behind package instances without end, except that a package is instantiated inside itself (DT0218). A read of a declaration before its elaboration ([0060](0060-packages-in-package-instances.md)) has a report of its own as well: the reason in strict mode, where it is an error (DT0917), and a warning otherwise, so that the unknown has a DT0600.

## Sources with errors

Lowering relies on what earlier stages say of a legal design. Alternatives where an error breaks that: report DT0601, which hides the design a consumer such as an editor could show; or lower the rest and have an unknown there. Decision: the second, and DT0601 stands for contradictions no source can bring about. Random faults in every fixture of `design` and `elab` test this. A missing expression has no text, so its place is that of what is around it; a statement without a label is named by its position; and what a table entry was made for before its owner turned out unknown is taken back, so that no table has an entry without a user.

## Consequences

- The version of the format is 2, because members and variants change: an object has the member `package`; a generic subprogram, of a unit or of a black box, has a `SubprogramActual` in place of a callee; a generic of a black box has a `kind`; the guard of a block has its signal beside its condition; a block can be `unknown`; a segment of a path can be an `alternative` of a generate statement. An index range can also be open in the actual of a generic type and in the values of a file type. That port defaults, declared objects, blocks and instances are no longer listed as pending would not have raised it.
- User-defined attributes stay pending until the statements are there, as the value of an attribute can be any expression and its owner a label of a statement.
- What typing or elaboration does not evaluate shows as an unknown with its reason, so the design reports limits that `elab` prints as `?`. A generic type or subprogram that a binding indication gives its actual itself is one of them, as is a generic subprogram of a package whose profile only another generic package gives.
- `Unit::children`, places and explanations stand beside a unit as before. A new unit in the middle of a hierarchy shifts the numbers of the units after it, never their content.
- Revert path: the change stores nothing outside a session. Reverting the commit gives version 1 back; a consumer pinned to a revision with version 2 keeps that revision.
