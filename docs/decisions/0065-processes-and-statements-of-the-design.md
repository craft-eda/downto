# 0065 • Processes and statements of the design

Context: [0064](0064-expressions-and-concurrent-assignments-of-the-design.md) gave the design typed expressions and the concurrent signal assignments. Process statements, concurrent procedure calls and assertions, and all sequential statements but those of an assignment were pending. This record covers them. The bodies of subprograms and the user-defined attributes stay pending as slices of their own.

## What counts as a process

The table of processes is complete only if every concurrent statement that is, or stands for, a process is in it. The passive statements of an entity are such statements (LRM 3.2.4), and so are those of the blocks of generate statements, once for each block. A PSL directive is a concurrent statement as well (LRM 11.1), and the tool keeps it as text. Alternatives for it:

- Leave it out. A consumer would take a unit for complete that lost an assertion, against DS-12.
- Keep `processes` pending in a unit that has one. The pending parts would then depend on the source, against DS-12 too.
- Give it as a process with a kind of its own, whose sensitivity and statement are unknown.

Decision: the third. A consumer that does not verify properties can skip processes of this kind and still see every other.

## Objects of a process

Elaboration evaluates the declarative part once for each block that has the process (LRM 14.5.5), so its objects belong to that block and their subtypes can differ from block to block. The process names its own objects, those of its packages included.

An initial value or constant can read a signal, which has no value in the elaborated design. Alternatives: an unknown, or the expression. Decision: the expression. A consumer evaluates it once, before the process first runs. A constant whose subtype leaves the index range open takes it from its value (LRM 5.3.2.2): from the subtype of the expression where that has a range, and otherwise the range is open until the design runs. This is the one object with an open subtype. A variable whose subtype itself depends on a signal has an unknown subtype.

A type of a process without a label needs a path, as every declaration has one (DS-3). It has the position of the process among the statements of its region without a label, as for blocks.

## Statements

Three things are written out that the source leaves to a rule, because a consumer would have to repeat name resolution to find them:

- The names a wait statement without a sensitivity clause waits on (LRM 10.2) stand where those of the clause would. They are the same rule as for `all`, and `elab` computes both.
- `next` and `exit` count the loops between them and the one they leave. Alternatives were its label, which is optional and can be hidden by that of an inner loop, or the number of the statement, which comes after its own body in the table and so is not known there.
- A force or release without a mode has the one the declaration of its target decides (LRM 10.5.2.1). An external name, and an alias of one, denotes an object that can be a port (LRM 6.6.2, 8.7). Its mode is that of the object to which elaboration bound the name. Where that is not known, the statement is unknown.

Defaults that are fixed by the language and read nothing stay out: the message and severity of an assertion or report, and the condition and timeout of a wait statement.

The parameter of a loop is an object with the base type of the range. A range with values is static. Otherwise its bounds are expressions, or the attribute of the array that gives it, and are evaluated when the loop begins (LRM 10.10).

Conditional and selected variable assignments and forces are the if and case statements they are equivalent to, as signal assignments are in 0064, and share their target in the same way.

Lowering keeps its own stack of the statements it is within, so no depth of nesting reaches the stack of the thread.

## How much is unknown

An error or an unsupported construct makes the smallest part unknown that still has a meaning around it. An expression with a type is unknown on its own. A statement of which an expression has no type is unknown as a whole, as decided in 0064. For a case statement with a choice that has no value, alternatives were an unknown choice or an unknown statement. An unknown choice leaves the meaning of every other alternative open, `others` above all, so a consumer could use none of them. Decision: the statement is unknown, with all it holds. A loop with a range that is not known is unknown for the same reason: how often its statements run decides what they do.

An error causes an unknown only where evaluation needed the part that has it. A legal construct that is not lowered therefore keeps its DT0600 beside an error elsewhere in the statement, as DS-12 has it.

## Consequences

- The version of the format is 4: `ProcessOrigin` has the variant `psl`, and a constant can have an open subtype. That statements and processes are there would not have raised it.
- `processes` leaves the list of pending parts, and with it the JSON has lists in place of `null` for `processes`, `exprs` and `stmts` that are empty. Pending are `subprograms` and `attributes`.
- A call of a subprogram of the design, a function or a procedure, keeps an unknown callee until its body is emitted. The one unknown stands for the subprogram in all blocks that declare it; an entry for each block is part of the slice of subprograms, as a body can read what differs between them.
- Revert path: nothing is stored outside a session. Reverting the commit gives version 3 back; a consumer pinned to a revision with version 4 keeps that revision.
