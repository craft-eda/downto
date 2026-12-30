# 0067 • A word-level stage on two rules

Status: accepted, with WS-1 to WS-15 of the [specification](../spec.md) and the slices W1 to W7 of the [plan](../plan.md).

LRM stands for IEEE Std 1076-2008, RTL for IEEE Std 1076.6-2004, the standard for register transfer level synthesis from VHDL.

Context: `design` states what an elaborated design is (DS-1 to DS-16). Its processes are sequential programs. A consumer that builds hardware needs something else: which value each signal is assigned from which others, and where a value is stored. Getting from one to the other means executing statement lists symbolically, expanding loops, inlining calls, finding clocks and stores, and knowing exactly when a process resumes.

Why a stage of its own: that work depends on the rules of VHDL and on nothing a consumer chooses. Bit encodings, cells and the consumer's own representation come after it.

Why in this tool: the rules concerned are those of drivers, sensitivity, delta cycles and predefined attributes (LRM 10.2, 10.5.2.2, 11.3, 14.7, 16.2.4). The tool already computes sensitivity sets, call shapes, static values and the identity of operations. A consumer that repeated the work would need a second reading of the same clauses, and two consumers would have two.

Why two rules: RTL says which shapes of a process model a register, a latch, a three-state driver or combinational logic (RTL 6), and which constructs are supported, ignored or not supported (RTL 8). LRM 16.8.1.1 refers to it. It is withdrawn and has no successor. It is written against the 2002 edition of the language (RTL 2), so it says nothing of what later editions add, and it permits an ignored construct to give results that differ from simulation (RTL 1.3). What a process does, on the other hand, is fully defined by LRM 11.3 and 14.7 for every construct there is. A result can be checked against that by a proof from the text and by a simulator.

Alternatives:

- Leave the lowering to consumers, from the output of `design`. The tool stays smaller. Every consumer then needs the rules above, and a mistake in one of them gives hardware that differs from the source without a diagnostic from anyone.
- RTL alone. It is a published list of shapes that many sources are written to. It has no answer for constructs newer than 2002, compares outputs only once a circuit has settled (RTL 5), and ignores initial values, delays and wait timeouts, so a result can follow it and still differ from the source.
- Conventions for patterns, without a rule of equivalence. It accepts the most sources with the least work. Nothing decides whether a pattern is right, a source one step outside a pattern is misread or rejected without a reason that follows from the language, and each new pattern is a matter of opinion.
- Simulation semantics alone. Every item is right, but nothing says which shapes a reader may count on, and a source that RTL supports could be refused without anyone noticing.
- RTL as the baseline of shapes, and equality with the simulation as the condition for every item.

Decision: the last.

- `word` is an optional stage after `design`. It turns each process, and each concurrent statement by its equivalent process, into items: combinational assignments, edge-triggered registers with asynchronous sets and resets, level-sensitive latches and tri-state drivers. Instances and black boxes keep the form the design gives them, with their generic values.
- **RTL is the baseline.** Each shape of RTL 6 is lowered, or its refusal is a row of the table below or of the list of departures after it. Each refusal says how RTL classifies the construct.
- **Equality decides.** An item is defined by a process of fixed form, its *defining process* (WS-4). A source process may be replaced by items only if each signal has the same value and the same events in every simulation cycle, for all values of its type (WS-2). Transactions that change no value are not compared, and where a design reads them, the drivers of that signal get no items. This also covers what RTL does not: the constructs of LRM listed in WS-5, and sources that have the effect of a supported shape in another form.
- **Every cycle, not every time step.** A signal that is right only once all delta cycles are over can still be one cycle late against a clock that passes through an assignment, and the register behind it then stores another value. Equality at the end of a time step does not carry over from the parts to the whole; equality in every cycle does (LRM 14.7.5.3).
- **What a process does decides, not how it is written.** The stage executes the statement list symbolically, once for a resumption without a clock edge and once for each edge. A reset tested before the edge or after it gives the same item.
- **All nine values.** Expressions stay the typed expressions of the design, with the identity of each operation (DS-11), so metalogical values pass through an item as they do through the source.
- **A register comes out plain.** Where an edge changes nothing, its data is its own stored value, by a multiplexer. Clock enables and synchronous resets are choices of a target technology, and both can be recovered from the multiplexers.
- **Anything else is refused** with its place and a reason from a closed list (WS-12). A refused process stays complete in the design. The stage never gives an item that is nearly right.
- Calls of subprograms of the design are inlined, and operations of the bundled packages stay calls by their identity.

## Where the two rules disagree

| Subject | RTL | Equality with the simulation | The stage | Decision |
|---|---|---|---|---|
| When values are compared | At the ports, once all delays have settled, for inputs without metalogical values; internal nodes need not match (RTL 5) | Every signal in every cycle, for all values (LRM 14.7.5) | The stricter one | 1 |
| Incomplete sensitivity list | The model shall list every signal read, except those read under a clock edge (RTL 6.2.1.1, 6.4, 8.9.2). A source that does not is outside the standard | Legal: the process keeps its old results until a listed signal changes (LRM 11.3) | Refused, naming the signals | 2 |
| `after` | Ignored (RTL 8.8.4.1, 8.9.5) | Delays the value (LRM 10.5.2.2) | Kept on the item | 3 |
| Initial values of signals and variables | Ignored (RTL 8.4.3.1) | The value until the first assignment (LRM 6.4.2.3, 6.4.2.4) | Given on the item | 4 |
| Assertions and reports | Ignored (RTL 8.8.2, 8.8.3, 8.9.4) | Assign no signal (LRM 10.3, 10.4) | No item, places listed | 5 |
| A metalogical or `'Z'` choice in a case statement | Treated as absent (RTL 8.8.8), as in LRM 16.8.2.4.5 for metalogical values and, by way of LRM 16.8.2.4.10, for `'Z'` | Chosen when the selector has that value (LRM 10.9) | Kept | 6 |
| `c'event and c = '1'` beside `rising_edge(c)` | The same rising edge (RTL 6.1.2.1) | Differ when the clock comes from or goes to a value other than `'0'` and `'1'` (LRM 16.2.4, 16.7) | Both are edges, and the item keeps the difference | 7 |
| Several wait statements on one edge | Supported (RTL 6.1.3.4) | An exact form exists, with a stored position in the process | Refused in the first version | 8 |
| The first run of a process whose wait statement comes last | Treated as if the process waited first (RTL 6.1.3.2) | The statements run once at the start, without an edge (LRM 14.7.5.2) | Refused if that run has an effect no item has | 8 |
| Timeout of a wait statement | Ignored (RTL 8.8.1) | Resumes the process (LRM 10.2) | Refused | 8 |
| `'Z'` assigned under a clock edge or in a latch | Models three-state logic; a note allows sequential elements on its inputs (RTL 6.3.1) | One item with both, or a cycle too late | Refused in the first version | 9 |
| Two edges in one cycle | Excluded: the edges shall be mutually exclusive (RTL 6.1.3.3) | The text decides (LRM 10.5.2.2, 10.8) | Clock branches in an order that gives the same, and refused if a target or variable of the process still differs | 15 |
| An assignment of a signal to itself | As though absent (RTL 6.2.1.1) | Stores what the signal has, which other drivers can decide (LRM 14.7.3.3) | Kept as a store only where the value is that of the own driver | none |
| Text between the comments that switch synthesis off and on | Ignored (RTL 7.2) | Part of the source: comments have no influence on execution (LRM 15.9) | Part of the source | 11 |
| Resolution functions other than `resolved` | Ignored (RTL 8.2.4) | Give the value of the signal (LRM 14.7.3.2) | Given as a table where the result does not depend on the order of the sources, else the signal is refused | 17 |
| Guarded assignment to a signal that is not of kind `bus` or `register` | An error (RTL 6.3.2) | Legal, the driver keeps its value (LRM 11.6) | A latch or register | none |

Further shapes of RTL 6 that are refused, each because no item is equal:

- An asynchronous condition on a variable that the same process changes at the edge, so that it acts at whichever event on the clock comes next. The rules of RTL 6.1.3.1 do not exclude it. Reason `unsettled`.
- A value assigned outside the edge branch from a stored variable together with a signal. RTL 6.1.3.1, example 7, allows statements there. Reason `state_mix`.
- Several clocks where both edges at once give what the items do not: separate if statements for one target of which the later one does not always assign, or a variable that one clock stores and the other reads after it. RTL 6.1.3.3 supports them on the ground that this does not happen. Reason `clock`. Its example 1 is refused too while the text between the comments counts, as that text gives a third value for both edges.
- A guard with an edge for a signal of kind `register` with several sources (RTL 6.1.3.6 does not limit them), or of kind `bus`, for which RTL 6.3.2 names no form of the guard. The driver is on for one cycle only. Reason `clock`.
- A guarded assignment with a delay to a signal of kind `register` with one source. Ending the guard removes a value still pending, which the stored form would keep. RTL ignores the delay, and 6.1.3.6 and 6.2.1.4 support the rest. Reason `delay`.
- A wait statement in a procedure that is called concurrently, which then waits twice (RTL 6.1.3.7, note 1). Reason `wait`.

RTL contradicts itself in four places. The stage follows equality in each:

- **A concurrent assignment that reads its own target.** RTL 8.9.5.1 and 8.9.5.2 do not support it, while example 2 of RTL 6.2.1.2 uses it.
- **What that example models.** It is called combinational there, while RTL 6.2.1.1 treats an identity assignment as absent unless an attribute says otherwise, which gives a latch. The stage gives a latch.
- **The value of an asynchronous load.** RTL 6.1.3.1 d asks for the signals that control such an assignment in the sensitivity list, RTL 8.9.2 for all signals read outside a clock edge, the value among them. Equality needs the second.
- **Example 3 of RTL 6.1.3.1.** A signal that selects an asynchronous assignment is missing from its list, against rule d of the same clause. The stage refuses it with `sensitivity`.

## Consequences

- The scope grows. DT-01 and DT-05 name the items of this stage (WS-1) as part of the project. All other hardware inference and synthesis eligibility stay outside, and the consumer maps the items to its own representation. Encodings, flattening, technology mapping and optimisation stay outside.
- There is a new public contract: the module `downto::word`, the command `downto word` and the format `downto-word 1`, versioned like the format of the design (DS-1). `downto-design` does not change, and a session that does not ask for words does no work for them.
- A consumer still has to encode types in bits, decide on metalogical and high-impedance values (LRM 16.8.2), treat initial values and power-up, map operations, resolve signals with several drivers, recover enables, synchronous resets and memories, act on the attributes of RTL 7.1, find combinational loops, and lay out clocks so that zero-delay order between them is kept or shown not to matter.
- The stage does not make the tool compliant with RTL. That needs every supported construct (RTL 1.2.2), and the table above lists departures.
- Some sources in common use are refused, and each refusal says what to change. The census of WS-12 shows how many in the corpus.
- The stage needs subprogram bodies (DS-10) and the identity of operations (DS-11) from the design stage, and objects behind external names from a later slice of it. Until these exist, the constructs that need them are refused with the reason `unknown`.
- The rule is testable by machine: the defining processes are VHDL, so source and items can be simulated side by side and compared in every cycle.
- Amends DT-01 and DT-05 as above, and [0059](0059-typed-design-for-consumers.md), which leaves inference with the consumer. It stays true that the design stage infers nothing. Supersedes nothing.
- Revert path: the stage only reads the design, so removing it changes no other output.

## What the texts do not settle

These are readings, not rulings of a text. Each is applied as stated.

- **Hardware at power-up.** LRM 14.7.5.2 defines the values at the start of a simulation and says nothing of a circuit. RTL 5 lets the comparison begin after a reset (decision 4).
- **Whether this stage is a synthesis tool** in the sense of LRM 16.8.1.2 and RTL 3.1.14. If it is, LRM 16.8.2 asks it to read a comparison with a static metalogical value as false, which differs from what a simulation gives, as LRM 16.8.2.1 acknowledges (decision 6).
- **`'Z'` through a variable.** LRM 16.8.2.4.10 gives a meaning to `'Z'` in a signal assignment and expressly none in a variable assignment, while RTL 6.3.1 speaks of any object. The equality rule covers both: a `'Z'` that reaches a driver by way of a variable is one in the driver.
- **`'EVENT` during initialization.** LRM 16.2.4 defines it for a simulation cycle, and the initialization phase (LRM 14.7.5.2) is not called one. The stage takes it as FALSE there, since the text assumes the initial value to have been present all along.
- **Sensitivity to an index of a constant**, as in `rom(addr)`. The literal rule of LRM 10.2 adds nothing for it. The stage uses the sets of the design, which add `addr` ([0061](0061-sensitivity-by-form-of-name-and-nested-signal-attributes.md)). By the literal text such an assignment would be refused.
- **Two edges at once.** RTL 6.1.3.3 leaves the check that they exclude each other to the user and does not say what a tool does if they do not (decision 15).
- **The order of the sources of a resolved signal.** LRM 14.7.3.2 gives none, and LRM 6.4.2.3 does not either. A function whose result depends on it has no value that the stage could give.
- **The index range of the parameter of a resolution function** for no source or for one. LRM 9.2.5 gives the range of a concatenation of elements, and one value is none. The stage gives a result only if the body of the function asks for nothing that differs between them or, for one source, if it is the same at every index value in both directions.
- **Ports of the root.** How they are connected is left to the implementation (LRM 14.2). The stage takes an input as a signal that something outside updates in simulation cycles.
- **After a violated assertion** of severity FAILURE the text does not say whether the model goes on (LRM 10.3). The rule compares executions that do.

## Decisions on the points left open

1. **Values are compared in every simulation cycle**, delta cycles included, not once everything has settled as in RTL 5. Trade-off: fewer sources are accepted, such as an output computed from a stored variable and an input in one process, but the result holds in a design where a clock passes through an assignment, and it satisfies RTL 5 too.
2. **An incomplete sensitivity list is refused**, naming the missing signals, in both modes. Trade-off: common sources such as `process (a)` with `y <= a and b;` need the word `all` or the missing name, but no hardware differs from the simulation. It is no row of the strict mode table, since the LRM gives such a source a meaning.
3. **A delay is kept on the item**, for one waveform element with a static delay, and not where a driver that is switched off becomes a stored value. Anything more is refused, and RTL does not support it either. Trade-off: a consumer has to drop the delay knowingly, as RTL would, instead of never seeing it.
4. **The initial value is always given**, with a mark that says whether the source wrote it. Without one it is the leftmost value of the type, `'U'` for a logic type but `'0'` for BIT. Trade-off: a consumer that follows RTL has a member to ignore, but nothing about the start of the simulation is lost.
5. **Assertions and reports give no item**, and the process lists the places of those left out. Trade-off: a consumer that verifies reads them from the design. An item with its condition can be added with a new version.
6. **The consumer applies the interpretation of metalogical and high-impedance values** (LRM 16.8.2, RTL 8.8.8), from expressions that keep all nine values. Trade-off: each consumer that wants two values does this work, but the stage has one rule of equality.
7. **An edge has the values it goes from and to**, exact for each form, not one rising and one falling edge as in RTL 6.1.2. Trade-off: the item says more than a consumer that follows RTL needs; it reads the direction alone.
8. **Several wait statements are refused in the first version.** One at the start or end is lowered. Several on the same edge (RTL 6.1.3.4) become a slice of their own once the census shows how many there are, with the position in the process as a stored state, which is exact. A timeout stays refused, and so does a process that assigns a value at the start of the simulation that no item gives. Trade-off: a shape that RTL supports waits for evidence that it is used.
9. **A register or latch that stores `'Z'` is refused in the first version**, as in `if rising_edge(c) then if oe = '1' then b <= d; else b <= 'Z'; end if; end if;`. If the census shows a need, it becomes one item, a tri-state driver whose enable and data are both registered, which the note in RTL 6.3.1 describes and which also serves a driver that `null` switches off at an edge. Trade-off: registered output enables have to be written as a process and an assignment, but no item is a delta cycle late.
10. **A memory has no item of its own.** An array written at an index that is not static is a register or latch of the array type, whose data is its stored value with one element replaced. Trade-off: a consumer has to match that form, which is exact and regular, to find ports, whose choice depends on the target.
11. **The stage reads no comment or attribute that directs synthesis** (RTL 7). Attributes are in the design for the consumer (DS-5), and text between the comments is part of the source. The attribute COMBINATIONAL changes no value, only the choice between a latch and a multiplexer with feedback. Trade-off: sources that rely on such comments can be refused. An option that leaves the text out before parsing, for every stage, is an issue of its own if sources need it.
12. **A refusal takes the whole process, with a warning**, and the exit status is that of `design`. Trade-off: one target that is refused costs the others of its process, but a design with a testbench around it does not fail. A consumer that needs all of it checks that the list of refusals is empty.
13. **A register whose clock an item of the same design drives has a mark** (WS-7), not a diagnostic, since the source is right. Trade-off: the stage does a search for each clock, and the consumer learns where a netlist without delta cycles can lose the order between a clock and the data it samples.
14. **The processes that drive a signal whose activity the design reads are refused** with `activity`, wherever in the hierarchy it is read, in a process or by way of a port map, by `'TRANSACTION`, `'ACTIVE`, `'QUIET`, `'LAST_ACTIVE` or a guard that depends on it. Trade-off: one such name costs all drivers of the signal their items, but the equality of the whole design holds, and no item lists signals that have no effect on its value. Such attributes are rare outside testbenches, and RTL 8.6.6 does not support them.
15. **Two clock edges in one cycle are refused** where a target or stored variable gets another value in the source than from the items. Trade-off: some sources that RTL 6.1.3.3 supports have to change, but no item is equal only under an assumption. One target is easily written with `elsif`, and a variable handed from one clock to another can be a signal.
16. **Each process has a budget of 1,048,576 steps**, which `--max-steps` changes (WS-15). Trade-off: a process with very long loops needs the option, but one process without end neither stops the stage nor takes from the next. The limit on the work of an elaboration ([0069](0069-limit-on-the-work-of-an-elaboration.md)) stays apart and does not count these steps.
17. **The result of a resolution function is given as a table over the values of its sources**, one step for each source, and not as an expression with the body of the function in it. The table has the same form for every function, and is taken from source to source in whatever order a consumer has them. A signal gets one only after its function was evaluated for the numbers of sources that it has. The form of the body decides only which evaluations tell the same. Alternatives: to name the function and leave its evaluation to the consumer, which would need its body and a second proof that the order does not matter; or to inline it for each signal, which grows with the number of sources and fixes an order that the LRM leaves open. Trade-off: functions of types with many values, such as vectors of a logic type or integers, are refused with `limit`, and so is one that uses an index of its parameter for more than reading it, if the index subtype is as large as NATURAL.
18. **A driver of type STD_ULOGIC that is `'Z'` on some paths is a three-state driver, whatever resolves its signal**, unless a function other than that of the logic package does. Each run of elements that is `'Z'` on the same paths has at least one item, and no item has elements that are `'Z'` on different paths. Two items next to each other can have the same enable. A value and `'Z'` chosen in an `assign` would be equal too, so the rule decides about the form alone. Alternatives: a `tristate` only for a signal with a resolution or with several sources, which hides the enable of a port that is one of several sources further up; or one for every type with a literal `'Z'`, which would call a value off that its function reads as another one. Trade-off: a consumer meets a three-state driver on a signal with one source, where RTL 6.3.1 expects a bus, and can take it as the choice that it is.
