# 0067 • A word-level stage on two rules

Status: proposed. Nothing in this record, in WS-1 to WS-15 of the [specification](../spec.md) or in the slices W1 to W7 of the [plan](../plan.md) is approved for implementation until the owner accepts it.

LRM stands for IEEE Std 1076-2008, RTL for IEEE Std 1076.6-2004, the standard for register transfer level synthesis from VHDL.

Context: `design` states what an elaborated design is (DS-1 to DS-14). Its processes are sequential programs. A consumer that builds hardware needs something else: which value each signal is assigned from which others, and where a value is stored. Getting from one to the other means executing statement lists symbolically, expanding loops, inlining calls, finding clocks and stores, and knowing exactly when a process resumes.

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

| Subject | RTL | Equality with the simulation | The stage, until the owner decides | Question |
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
| Resolution functions other than `resolved` | Ignored (RTL 8.2.4) | Give the value of the signal (LRM 14.7.3.2) | The signal is refused | none |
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

- The scope grows. DT-01 names hardware inference and synthesis eligibility as outside the initial project, and DT-05 leaves the lowering to words to a consumer. On acceptance both sentences change to refer to WS-1. Encodings, flattening, technology mapping and optimisation stay outside.
- There is a new public contract: the module `downto::word`, the command `downto word` and the format `downto-word 1`, versioned like the format of the design (DS-1). `downto-design` does not change, and a session that does not ask for words does no work for them.
- A consumer still has to encode types in bits, decide on metalogical and high-impedance values (LRM 16.8.2), treat initial values and power-up, map operations, resolve signals with several drivers, recover enables, synchronous resets and memories, act on the attributes of RTL 7.1, find combinational loops, and lay out clocks so that zero-delay order between them is kept or shown not to matter.
- The stage does not make the tool compliant with RTL. That needs every supported construct (RTL 1.2.2), and the table above lists departures.
- Some sources in common use are refused, and each refusal says what to change. The census of WS-12 shows how many in the corpus.
- The stage needs subprogram bodies (DS-10) and the identity of operations (DS-11) from the design stage, and objects behind external names from a later slice of it. Until these exist, the constructs that need them are refused with the reason `unknown`.
- The rule is testable by machine: the defining processes are VHDL, so source and items can be simulated side by side and compared in every cycle.
- Amends on acceptance: DT-01 and DT-05 as above, and [0059](0059-typed-design-for-consumers.md), which leaves inference with the consumer. It stays true that the design stage infers nothing. Supersedes nothing.
- Revert path: the stage only reads the design, so removing it changes no other output.

## What the texts do not settle

These are readings, not rulings of a text. Each is applied as stated until the owner decides otherwise.

- **Hardware at power-up.** LRM 14.7.5.2 defines the values at the start of a simulation and says nothing of a circuit. RTL 5 lets the comparison begin after a reset (question 4).
- **Whether this stage is a synthesis tool** in the sense of LRM 16.8.1.2 and RTL 3.1.14. If it is, LRM 16.8.2 asks it to read a comparison with a static metalogical value as false, which differs from what a simulation gives, as LRM 16.8.2.1 acknowledges (question 6).
- **`'Z'` through a variable.** LRM 16.8.2.4.10 gives a meaning to `'Z'` in a signal assignment and expressly none in a variable assignment, while RTL 6.3.1 speaks of any object. The equality rule covers both: a `'Z'` that reaches a driver by way of a variable is one in the driver.
- **`'EVENT` during initialization.** LRM 16.2.4 defines it for a simulation cycle, and the initialization phase (LRM 14.7.5.2) is not called one. The stage takes it as FALSE there, since the text assumes the initial value to have been present all along.
- **Sensitivity to an index of a constant**, as in `rom(addr)`. The literal rule of LRM 10.2 adds nothing for it. The stage uses the sets of the design, which add `addr` ([0061](0061-sensitivity-by-form-of-name-and-nested-signal-attributes.md)). By the literal text such an assignment would be refused.
- **Two edges at once.** RTL 6.1.3.3 leaves the check that they exclude each other to the user and does not say what a tool does if they do not (question 15).
- **Ports of the root.** How they are connected is left to the implementation (LRM 14.2). The stage takes an input as a signal that something outside updates in simulation cycles.
- **After a violated assertion** of severity FAILURE the text does not say whether the model goes on (LRM 10.3). The rule compares executions that do.

## Open questions for the owner

1. **Where are values compared?**
   - (a) In every simulation cycle, delta cycles included.
   - (b) Once everything has settled, as RTL 5 does.
   - (b) accepts more, such as an output computed from a stored variable and an input in one process, but does not carry over to a design in which a clock passes through an assignment. Recommendation: (a). A result that satisfies (a) satisfies (b).
2. **An incomplete sensitivity list**, such as `process (a)` with `y <= a and b;`. Neither rule gives it an item: RTL excludes the model, and by the LRM `y` does not follow `b`.
   - (a) Refuse, naming the missing signals.
   - (b) Lower as if the list were complete, with a warning, and refuse under `--strict`.
   - (b) gives hardware that differs from the simulation, and it is not a deviation of the kind the strict mode table lists: those are sources the LRM excludes, and here it gives a meaning. Recommendation: (a). The fix is one word, `all`, or the missing name.
3. **Delays**, such as `q <= d after 1 ns;`.
   - (a) Keep the delay on the item, which is exact, and let the consumer drop it knowingly, as RTL would.
   - (b) Drop it with a warning, as RTL 1.3 says of ignored constructs.
   - (c) Refuse.
   - Recommendation: (a), for one waveform element with a static delay, and not where a driver that is switched off becomes a stored value. Anything more is refused, and RTL does not support it either.
4. **Initial values.** A register has one whether or not the source writes it: without one it is the leftmost value of the type, `'U'` for a logic type but `'0'` for BIT.
   - (a) Give the value, and say whether the source wrote it.
   - (b) Give only written ones.
   - (c) Leave them out with a warning, as RTL does.
   - Recommendation: (a). A consumer that follows RTL ignores the member.
5. **Assertions and reports.**
   - (a) No item; the process lists the places of those left out.
   - (b) An item with its condition, for a consumer that verifies.
   - Recommendation: (a). It agrees with RTL, the design has them in full, and (b) can be added with a new version.
6. **Who applies the interpretation of metalogical and high-impedance values** in LRM 16.8.2 and RTL 8.8.8?
   - (a) The consumer, from expressions that keep all nine values.
   - (b) The stage, so that for instance `a = 'X'` is false and a case choice with `'-'` is gone.
   - Recommendation: (a). It keeps one rule of equality, and a consumer that wants two values has the clauses to follow.
7. **The edge of a clock.**
   - (a) An edge with the values it goes from and to, exact for each form.
   - (b) One rising and one falling edge as in RTL 6.1.2, exact only while the clock is `'0'` or `'1'`.
   - Recommendation: (a). A consumer that follows RTL reads the direction alone.
8. **Several wait statements.** One at the start or end is lowered. RTL 6.1.3.4 supports several on the same edge.
   - (a) Refuse them in the first version, and add them as a slice of their own once the census shows how many there are. The position in the process becomes a stored state, which is exact.
   - (b) Add them now, to W5a.
   - (c) Never.
   - Recommendation: (a). A timeout stays refused in each case. So does a process that assigns a value at the start of the simulation that no item gives.
9. **A register or latch that stores `'Z'`**, as in `if rising_edge(c) then if oe = '1' then b <= d; else b <= 'Z'; end if; end if;`.
   - (a) Refuse.
   - (b) A tri-state driver whose enable and data are both registered, as one item. This is what the note in RTL 6.3.1 describes. The same form would serve a driver that is switched off by `null` at an edge.
   - (c) Two registers and a tri-state driver, one delta cycle late and so against question 1 (a).
   - Recommendation: (a) in the first version, and (b) if the census shows a need.
10. **Memories.** RTL 6.5 describes ROM and RAM as arrays read or stored like any other, and leaves the choice of a cell to attributes.
    - (a) No item: an array that is written at an index that is not static is a register or latch of the array type, whose data is its stored value with one element replaced.
    - (b) An item with ports.
    - Recommendation: (a). The form is exact and regular enough to match, while the choice of ports depends on the target.
11. **Comments and attributes that direct synthesis** (RTL 7).
    - (a) The stage reads neither. Attributes are in the design for the consumer (DS-5). Text between the comments is part of the source.
    - (b) An option that leaves such text out before parsing, for every stage, so that the source compared is the remaining text.
    - Recommendation: (a), and (b) later as an issue of its own if sources need it. The attribute COMBINATIONAL changes no value, only the choice between a latch and a multiplexer with feedback.
12. **How much one refusal takes with it, and what the command returns.**
    - (a) The whole process is refused, with a warning, and the exit status is that of `design`.
    - (b) Only the target concerned is refused.
    - (c) As (a), with an error and a failing status.
    - Recommendation: (a). Half a process is of little use to a reader, and a design with a testbench around it always has refused processes. A consumer that needs all of it checks that the list of refusals is empty.
13. **Clocks that pass through logic or an assignment**, such as a gated clock. The items are exact, but a netlist without delta cycles can lose the order between such a clock and the data it samples.
    - (a) Leave it to the consumer.
    - (b) Mark each register whose clock an item of the same design drives.
    - Recommendation: (b), as a mark and not as a diagnostic, since the source is right.
14. **A design that reads whether a signal is active**, in a process or by way of a port map, by `'TRANSACTION`, `'ACTIVE`, `'QUIET`, `'LAST_ACTIVE` or a guard that depends on it. An item does not run in the same cycles as its source, so such a reader can see the difference.
    - (a) Refuse the processes that drive such a signal, wherever in the hierarchy it is read, with a reason of its own.
    - (b) Give the items, and warn at the reader that its results can differ.
    - (c) Let every item run as often as its source, by listing all signals the source waits for.
    - (b) gives up equality for the whole design. (c) puts signals on every item that have no effect on its value. Recommendation: (a). Such attributes are rare outside testbenches, and RTL 8.6.6 does not support them.
15. **Two clock edges in one cycle** of one process, where a target or stored variable gets another value in the source than from the items.
    - (a) Refuse.
    - (b) Lower, and note on the item that it assumes the edges to exclude each other, as RTL 6.1.3.3 requires of the source.
    - Recommendation: (a), so that no item is equal only under an assumption. One target is easily written with `elsif`, and a variable handed from one clock to another can be a signal.
