# 0022 • Rules of sequential statements

Context: expression typing ([0016](0016-expression-typing.md)) gives every expression of a process or subprogram body its type, but a statement can be illegal with every expression well typed. Its target can be a constant, it can wait inside a function, a return can lack its value, a sensitivity list can name a variable, an actual can be of the wrong class for its formal, and a pure function can read a signal declared outside it. IEEE 1076-2008 states these rules in clause 10 and in 4.2.2.1, 4.2.2.3, 4.3, 6.5.2, 8.1 and 11.3. They need the class, mode and origin of the object a name denotes, where the body stands (in a process, function or procedure, inside a protected type body), and the overload expression typing chose. They need no values.

Alternatives:

- Check the rules during name resolution. Resolution does not know which overload a call denotes, or whether `a(i)` is an indexed name or a call, so it cannot tell the object a target or actual denotes.
- A pass of its own per body, as a separate query. It would read the same resolution and facts again and keep a second copy of the body's context.
- Check the rules where expression typing visits each statement, after the statement's expressions are typed, in the same query.

Decision:

- The rules run in `infer_arena` after the expressions of each statement are typed, in process and subprogram bodies. Concurrent statements are left to the slice that types them; the rules are written so it can apply them.
- What a name denotes follows its resolution: the declaration's class (constant, signal, variable or file), its origin (an object declaration, shared variable, generic, port, parameter, loop or generate parameter) and mode. An element or slice denotes a part of its prefix's object, and a selected or indexed name of an access value, or `.all`, denotes a variable (LRM 5.4.1). An object alias denotes the object it names (LRM 6.6.2), followed by a query keyed by the alias. A name whose declaration or interpretation typing does not know is never diagnosed.
- The rules, each diagnosed once at its statement or expression:
  - DT0335: the target of a signal assignment, force or release denotes a signal (LRM 10.5.2.1); the target of a variable assignment denotes a variable (LRM 10.6.2.1), not of a protected type. A loop or generate parameter is a constant (LRM 6.4.2.2, 10.10).
  - DT0336: a signal or variable assignment does not update an interface object of mode in or linkage (LRM 6.5.2), and a force of mode out does not target a port of mode in (LRM 10.5.2.1).
  - DT0337: a procedure declared outside a process drives only its formal signal parameters, and passes only those to an out or inout signal parameter (LRM 10.5.2.2).
  - DT0338: no wait statement in a function, in a subprogram whose body is within a protected type body, or in a process with a sensitivity list; and no call there of a procedure whose own body contains one, where that body is in the design unit of the call, which for a procedure declared in a package is its package body (LRM 10.2, 11.3).
  - DT0339: a return statement stands in a subprogram body, with an expression exactly in a function (LRM 10.13).
  - DT0340: a sensitivity list names signals that may be read: not a port of mode linkage nor a signal parameter of mode out (LRM 10.2, 11.3, 6.5.2), each by a static name (LRM 8.1).
  - DT0341: the actual of a signal parameter is a static name of a signal (LRM 4.2.2.3), of a variable parameter a name of a variable, of a file parameter a name of a file (LRM 4.2.2.1).
  - DT0345: no expression reads a signal parameter of mode out, nor a port or signal parameter of mode linkage other than as the actual for a formal of mode linkage (LRM 6.5.2). A name read is one other than an assignment target, an attribute prefix, a sensitivity list name, an alias declaration's name, a formal part, or the actual for a procedure parameter of a mode other than in.
- A name is not static when an index expression or discrete range in it has a primary, outside an attribute prefix, that denotes a variable, a signal or a loop parameter: none of them is globally static (LRM 9.4.3). A primary whose staticness needs more, such as a constant declared in a subprogram or a call of an impure function, is not judged.
  - DT0342: a pure function references no signal or variable declared outside it, shared variables and ports included, no explicitly declared file object wherever it is declared, and calls no impure function (LRM 4.3).
  - DT0343: a case expression is of a discrete type or a one-dimensional character array type, and a matching case expression of BIT, STD_ULOGIC or a one-dimensional array of either (LRM 10.9), also in a selected assignment (LRM 10.5.4, 10.6.4).
  - DT0344: a null waveform element assigns only a guarded signal (LRM 10.5.2.2).
- Where the text leaves a case open, typing diagnoses nothing:
  - A port of mode in passed to an out or inout signal parameter. LRM 6.5.2 lists the assignments that may not update an object of mode in and leaves association out; both reference tools reject it.
  - An impure function declared outside a process that assigns a signal. LRM 10.5.2.2 states the driver rule for procedures only; both reference tools reject it.
  - The prefix of an attribute name in a pure function, such as `s'LENGTH` of an outer signal. Whether that references the signal is open; both tools accept `'LENGTH`, and GHDL rejects `'LAST_VALUE` where NVC accepts it.
  - An actual of a variable parameter written as a conversion function or type conversion of one designator (LRM 6.5.7.1).
  - A file declared in a pure function and never referenced. LRM 4.3 forbids a reference, not the declaration; both tools reject the declaration.
- Not checked yet: the staticness of names beyond the primaries above, the parent rules that follow calls through other subprograms (a pure function calling a procedure that reads a signal, a procedure that waits through another procedure), the rules on aggregate targets, which the aggregate slice decides, and actuals of protected type methods, which typing defers.
- Where a reference tool accepts a program the text rejects, typing follows the text: GHDL 6.1.0 accepts a wait in a protected type body's procedure, a pure function calling `NOW` or reading a file declared outside it, a variable assignment of a protected type and a matching case on INTEGER; NVC 1.23.1 accepts a process with sensitivity list `all` calling a procedure that waits. GHDL 6.1.0 does not parse a force mode.

Consequences:

- `downto types` reports DT0335 to DT0345. Every corpus design and the bundled STD and IEEE units still type with no diagnostic.
- An edit inside a procedure body reaches a caller's typing only through whether the procedure waits, a query that backdates; an edit of an alias declaration only through the object it denotes.
- The concurrent slice applies the same rules to concurrent assignments, procedure calls and processes' equivalents.
