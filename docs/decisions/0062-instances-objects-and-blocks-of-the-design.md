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

Decision: the third, `SubprogramActual`. A declaration of the design entity around the unit is named by the path to it. Units whose generics are equal stay one unit, also where different instances of that design entity instantiate them: which instance it is matters only to a subprogram that reads the declarations around it, and the slice that emits bodies (DS-10) decides how such a callee is told apart. A call through the generic subprogram becomes a call of what it denotes, so nothing published here changes with it.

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

## Reasons

What a unit lacks can be given wrongly far above it. The stage looks for the error at the actual, at the default of the component, in the map, in the binding, and at the statement, and carries what it finds down the hierarchy, so each unit cites the error and none adds a warning. A shared unit cites the reason of its first instance: to keep units apart by the reason they lack something would undo sharing in designs with an error, and to list all reasons would make the size of a unit depend on the number of its instances.

A call into a package instance whose subprograms need the block that declares it stops with DT0470. That is a limit of the tool with a warning of its own, so an error elsewhere on the way is not its reason.

## Consequences

- The version of the format is 2, because members and variants change: an object has the member `package`; a generic subprogram, of a unit or of a black box, has a `SubprogramActual` in place of a callee; a generic of a black box has a `kind`; the guard of a block has its signal beside its condition; a block can be `unknown`; a segment of a path can be an `alternative` of a generate statement. An index range can also be open in the actual of a generic type and in the values of a file type. That port defaults, declared objects, blocks and instances are no longer listed as pending would not have raised it.
- User-defined attributes stay pending until the statements are there, as the value of an attribute can be any expression and its owner a label of a statement.
- What typing or elaboration does not evaluate shows as an unknown with its reason, so the design reports limits that `elab` prints as `?`. A generic type or subprogram that a binding indication gives its actual itself is one of them, as is a generic subprogram of a package whose profile only another generic package gives.
- `Unit::children`, places and explanations stand beside a unit as before. A new unit in the middle of a hierarchy shifts the numbers of the units after it, never their content.
- Revert path: the change stores nothing outside a session. Reverting the commit gives version 1 back; a consumer pinned to a revision with version 2 keeps that revision.
