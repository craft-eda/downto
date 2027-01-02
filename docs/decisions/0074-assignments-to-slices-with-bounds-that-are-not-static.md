# 0074 • Assignments to slices with bounds that are not static in the word-level stage

Context: a write of one byte or word of a wide register, as `q(8 * n + 7 downto 8 * n) <= d;`, is frequent in real designs, for example in width converters and in memories with byte enables. The stage refused it ([#435](https://github.com/craft-eda/downto/issues/435)), although it lowers a write at an index that is not static and a read of such a slice. A consumer needs the number of elements that change, which two expressions for the bounds do not tell at once. IEEE Std 1076.6-2004 has static bounds only (8.6.5), so the text of the language alone decides.

Alternatives for the form of the item:

- One `update` for each element, at the index `n`, `n + 1` and so on. It needs nothing of a consumer, but it hides one write port of a memory behind many, and the items grow with the width.
- A new kind of step with a low bound and a width, as other tools have it. It is easy for a consumer, but the direction and the bounds of the source are lost, and a read of the same slice has another form.
- The slice with the bounds of the source, as a read has it. The model has this form already. The number of elements has to stand elsewhere.

Alternatives for the number of elements:

- The distance of the bounds alone. `q(n downto 0) <= d;` stays refused, although `d` tells the number.
- The length of the value alone. Many values have no length that the stage knows, such as an operation on slices, and `(others => '0')` has none of its own.
- Any arithmetic that shows two bounds to have a fixed distance, such as the laws of `mod`. It has no natural end.

Decision:

- The last step of the `update` is the slice, with the bounds of the source as expressions. The subtype of the value has a static index range with the number of elements. The version of the format stays.
- The number is the distance of the bounds where these are the same expressions in sums, differences, products with a static factor and conversions between integer types, and else the length of the value. If both are known they have to agree, as the text makes anything else an error (LRM 10.5.2.2, 10.6.2.2). If none is known the assignment is refused with `unknown`.
- To find the distance, no more than 256 expressions are followed for an assignment. A process can build a long sum that each of its assignments would follow again.
- An execution with a bound outside the index range of the prefix is an error (LRM 8.5), which WS-2 leaves out. The `update` has no value there. The requirement says in words that it never stands for an assignment to a neighbour of the prefix, as a consumer that adds places in bits would give.
- An assignment that is an error each time it is executed is refused and not left to a consumer: a number of elements that differs, a slice longer than its prefix, and a direction that is not that of the prefix. The last holds for reads too, which had an item before.
- This does not look at the condition in front of the slice. A subprogram can have a slice for each direction and choose by `s'ascending`, so a condition that is static at the call is worked out, and `and` and `or` of BOOLEAN are decided by either operand: in `e = '1' and s'ascending` the value of `e` does not matter for an actual with `downto`. What such a condition excludes is not executed and gives no expression. A condition that is never true but not known to be false leaves the process refused, as `a = '1' and a = '0'`. To keep the slice in the item instead was rejected, as a consumer would meet a slice without a meaning.
- The same errors are refused where a loop makes the bounds static, also behind an index that is not static.
- A null slice assigns nothing. Its bounds can be outside the index range, but its direction has to be that of the prefix (LRM 8.5).
- The design gives a named aggregate the direction of the slice that it is assigned to (LRM 9.3.3.3). It had that of the index subtype. In a loop such as `for k in 0 to 1 loop q(2 * k + 1 downto 2 * k) <= (1 => a, 0 => b); end loop;` the two elements were exchanged in the items, without a message.

Consequences:

- Consumers meet a slice with `dynamic` bounds in the parts of an `update`. One that knew static bounds alone has to read the number of elements from the subtype of the value, and one of the bounds.
- The index range of an aggregate in the output of `downto design` changes for such a target.
- A process with a read of a slice in the wrong direction has no items any more, unless a static condition excludes the read.
- A condition that an attribute of an index range decides at a call is not in the items any more. In a process with a loop or a call that holds too where a constant decides, as in `if valid = '1' or not SIM then`: a branch that is never taken is left out of the item, with its place.
- A target whose only assignments are in such branches is never assigned. It is a `latch` with the enable FALSE, as in `if rising_edge(clk) then if e = '1' and SIM then r <= d; end if; end if;` with a FALSE constant `SIM` in a process with a loop or a call. It was a `register` that holds its value.
- Limits: concurrent assignments with such a slice or an index that is not static in the target, aliases with index values of their own, aggregates that are targets, and a `'Z'` in the value are refused. So is a slice whose number of elements depends on a signal.
- Revert path: the change alters no stored data, so reverting the commits restores the refusals, and with them the exchanged elements in loops.
