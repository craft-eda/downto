# 0076 • Variables that a process reads before it assigns them

LRM stands for IEEE Std 1076-2008, RTL for IEEE Std 1076.6-2004.

Context: in `process (all)`, `q <= v; v := a;` gives `q` the value that `a` had in the run before, as a variable keeps its value from run to run (LRM 6.4.2.4, 11.3). [0067](0067-word-level-stage.md) asks that an item equals its source in every cycle, and no item does here: the value depends on when the process ran last. So the stage refused the process with `unsettled`. Designs in use have such processes, where an assignment stands below its first use by mistake. Microwatt has one in its data cache. They work in simulation, as the process runs several times while its inputs settle, and synthesis tools give the combinational logic that was meant. RTL 6.4 b leaves open what a variable that is read before it is updated models. The refusal costs all signals of the process, and a consumer that replaces another frontend cannot do without them.

Alternatives:

- Refuse the process, as before. Nothing is lowered that differs from the simulation, but the user has to change a source that other tools accept.
- Give the variable a latch or a stored state. The process would stay close to the source, but no item has the time of the store: the source stores at each run, whatever event causes it. RTL has no such element.
- Repeat the statements of the process in the source before it is lowered, a fixed number of times. It gives the same values, but the work grows with the number of repetitions times the size of the process, and each process would pay for it or be executed again.
- Take the settled value only if an option asks for it. Most users would meet the refusal first, and the warning says the same without one.
- Take the settled value in silence. A difference from the simulation would be found by chance.

Decision:

- A process without an edge that reads a variable before it assigns it has the items for the values that its drivers have once it has run again for the same signals until nothing changes. This is the default.
- **How it is found.** In the expression that a run leaves in a driver, the expression that a run leaves in the variable takes the place of each read from the run before, until there is none. Where a variable leads back to itself, the process has no settled value. This proves that the result depends neither on what the variables had before nor on the number of runs, for every case of the conditions at once.
- **How many runs.** As many as the longest chain of variables needs, which is at most one more than there are variables and parts of them. A smaller fixed number would refuse a chain for its length alone. Each expression is rewritten once whatever the length, so a limit has no cost to save, and the budget of steps (WS-15) stays the bound.
- **What stays refused.** A variable that keeps or changes its value from run to run on some path, a driver that can keep what it got, a process with an edge, with a condition to wait for or with a single run. A value that reads a signal the process drives is refused too: the run changes the signal, so there is no second run for the same signals, and the chain would go through the signals in later cycles. An operation that could be an error for operands that the process never has together is refused, as the item would give a value, or an error, that no run of the source has.
- **Nothing else changes.** The settled value is only looked for where the process had been refused with `unsettled`. All other processes have the same items.
- **The promise of WS-2 gets a named exception.** The items are equal in every cycle to the source with the statements of this process repeated in each run, and WS-2 lists what differs from the source as it is: the time until the process runs again, which has no bound, the start of the simulation, and what other processes store in between.
- **The user is told.** Each such variable has a warning, DT0922, at its first read, with the place of its first assignment. It is a row of the table of [0033](0033-strict-mode.md), so `--strict` makes it an error. The design is the same in both modes. The words are not: a run with an error has no items (WS-13). Only the word stage finds the read, as the design stage does not execute processes, and it reports those on which an item depends and no others.
- **The consumer is told.** Each item with such a value has the mark `settled`, and its process lists the variables. By the rule of DS-1 that raises the version of the format to 2. The exceptions of 0067, decisions 20 and 22, are for additions that leave the meaning of an item alone. Here a consumer that does not know the mark would take the item for one that equals its source.

Consequences:

- Items can differ from the simulation of the source. A consumer that proves equality with the source has to exclude the marked items or repeat the statements of their processes.
- A register that samples a marked signal can have another value than in a simulation of the source, for longer than the process takes to settle. Synthesis tools have that difference too.
- Every consumer of `downto-word 1` has to accept version 2.
- A process that is refused although it settles: where a variable is read and assigned under the same condition and kept otherwise, where the values are equal by the laws of an operation alone, and where the error that an operation could have is excluded by a condition. Each can be added without a change of the format.
- Amends 0067: its decision that equality alone decides has this one exception, and a variable that is read first and then assigned on every path is no longer refused in each case.
- Revert path: the change stores nothing outside a session. Without it the processes are refused with `unsettled` again, and the version goes back with the two members.
