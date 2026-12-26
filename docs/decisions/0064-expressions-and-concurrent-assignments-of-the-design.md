# 0064 • Expressions and concurrent assignments of the design

Context: [0059](0059-typed-design-for-consumers.md) fixed a table of expressions and one of statements, and [0062](0062-instances-objects-and-blocks-of-the-design.md) filled the first with names and values alone. An expression of signals was unknown wherever it stood. Guard conditions were most of what the designs of the corpus left unknown. This record covers expressions as typed trees and concurrent signal assignments, the smallest statements that hold every kind of them.

## Where a tree comes from

Alternatives:

- Lower the syntax and let the consumer resolve operators. It would repeat overload resolution, and could disagree with it.
- Lower what typing recorded for each expression: the operation it chose, the conversion or call it took a name for, and the subtype evaluation gives.

Decision: the second. An expression with a value stays that value, so a tree begins only where evaluation stops because something is not known before the design runs. When evaluation stops for another reason the entry is an unknown that cites it. The two are told apart by the kind of stop and by what the expression reads, never by the absence of a value.

The functions among the predefined attributes, `pos` and `succ` for example, are functions of a scalar subtype and not of a prefix with a value (LRM 16.2.2). Alternatives were an attribute with a type as its prefix, for which the table has no expression; the name alone as a predefined operation, which loses the subtype; or an operation of its own. Decision: `Operation::Attribute`, with the subtype and the name.

## The subtype conversion of an assignment

DS-9 has it written out. Alternatives: at every array assignment, which adds an expression that says nothing to most of them; never, as a consumer can compare the subtypes; or where the index ranges differ. Decision: the third. The ranges compared are those of the array and of its elements at every depth, those in the elements of a record among them, as the conversion covers them too (LRM 9.3.6). A static range of the target that the value does not have, because its own is another or is known only when the design runs, gives a conversion. A consumer that sees none can connect element by element, unless the subtype of the target itself has a range that is known only when the design runs, which that subtype says.

## Processes of assignments

A concurrent assignment is its equivalent process (LRM 11.6). Its sensitivity is the one `elab` computes ([0061](0061-sensitivity-by-form-of-name-and-nested-signal-attributes.md)), with GUARD added by the design stage, so both report the same names. A test compares them for every design of the corpus. An assignment that reads no signal has an empty set, which means that it runs once.

A conditional or selected assignment repeats its target in every branch. Alternatives: copy the target for each branch, which makes a target of many signals under many conditions a product of both sizes; or share the expression. Decision: share it, and the pulse rejection limit with it. This is an exception to the rule that an expression has one user, and stays linear in the source.

For a guarded target LRM 11.6 has one disconnection for each scalar subelement. Alternatives: write them all, which makes a wide bus as many statements as it has elements; or assign `null` to the whole target. Decision: the second, which means the same. The time is that of the disconnection specification in the declarative part of the signal (LRM 7.4). The whole target has one time only where one specification covers it. For an aggregate with a specification for any of its signals, and for a signal with a specification for a part of it, the statement is unknown. So is a guarded assignment to an alias, as whether the alias names all of the signal is not followed.

## Names of a guard condition

The guard condition of a block statement stands between its label and its header. A declaration is visible from its end on (LRM 12.3), and the block's own come after the condition, as does the implicit declaration of GUARD, which the condition gives its value (LRM 11.2). Alternatives: look the names up in the block, which finds a port of the block, or the GUARD that the condition defines, in its own definition; or in the region around the block. Decision: the second. It is the binding of the names that changes, so every stage agrees on them.

## Reasons

An error in one part of an assignment can take the types of the others away. Alternatives: an unknown for each part without a type, of which all but one have no error of their own to cite; or one for the statement. Decision: the second where a target, value, condition or selector has no type, with the error found in the statement. An error that leaves the types, such as a choice that is not static, makes the expression unknown that has it.

A user's function is an unknown callee, once for each unit, and its calls keep their arguments. A consumer finds the call where it is and the reason in one place.

The index of a name can be outside of the index range in a branch that is never executed, as in a generate statement for the last bit. LRM 8.4 makes that an error of the evaluation of the name. Alternatives were an unknown, which has no error to cite, or the name as it is. Decision: the name.

## Consequences

- The version of the format is 3: `Operation` has the variant `attribute`, and two expressions of an assignment can have more than one user. That expressions which were unknown are known, and that processes of assignments are in the table, would not have raised it.
- `processes` stays pending while the table has only those of concurrent signal assignments. A consumer that needs all behaviour still refuses such a unit; one that needs only the assignments can read them.
- Revert path: nothing is stored outside a session. Reverting the commit gives version 2 back; a consumer pinned to a revision with version 3 keeps that revision.
