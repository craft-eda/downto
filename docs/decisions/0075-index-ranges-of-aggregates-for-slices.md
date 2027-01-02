# 0075 • The index ranges of aggregates that are assigned to slices

Context: an aggregate that is assigned to a slice has its index range from the slice (LRM 9.3.3.3 e). In a loop such as `for i in 0 to 7 loop q(i * 8 + 7 downto i * 8) <= (others => a); end loop;` the design does not know the bounds, and the word-level stage, which executes the loop, left the index range of the aggregate open ([#436](https://github.com/craft-eda/downto/issues/436)). A consumer then had no length for it. The elements of an aggregate had no context at all where the slice has bounds that are not static: in `w(n + 1 downto n) <= (others => (1 => a, 0 => b));` with words of `1 downto 0` the inner one went from `0 to 1`, and its elements got to the word in the reverse order. [0074](0074-assignments-to-slices-with-bounds-that-are-not-static.md) had given the outer one its direction.

Alternatives:

- Leave the index range open, and let consumers take it from the conversion around the aggregate. Each consumer needs a rule for an aggregate that no other value needs, and an aggregate in parts of another value has no conversion around it.
- Give every aggregate the subtype of the target of its assignment in the design. The bounds would be expressions, and a type of the design has no bounds that change while a statement runs again.
- Find the index range when an item is complete, from what uses the aggregate. It is a search, and one aggregate can have several users.

Decision:

- The stage evaluates the bounds of the slice before the aggregate, once for each execution of the assignment, and the aggregate has its index range from them by LRM 9.3.3.3. The design gives the direction that is written, and the subtype of the elements.
- An assignment that the text makes an error in every execution has no item: a choice outside the slice, a part in the other direction, another number of elements. These were accepted, and no value for them would be right.
- A slice with static bounds keeps them in the design where it is one of a slice or an element whose place is not static, as in `v(n + 3 downto n)(3 downto 2) := (3 => a, 2 => b);`. They were lost, and the aggregate went from 2 to 3, so `a` and `b` were exchanged. A part of the other direction is refused for such a slice as well.
- For a null slice the choices of an aggregate with `others` are not checked. LRM 9.3.3.3 makes the check that they belong to the index subtype only "for the evaluation of an aggregate that is not a null array", and by 9.3.3.1 an association can have no elements and `others` stands for the remaining ones, "if any". So `v(k - 1 downto 0) := (0 => a, others => b);` changes nothing where `k` is 0. The text is less direct for `(a, others => b)`, as the expression of an element by position "specifies one element of the aggregate value" (9.3.3.3) and a null array has none. No clause makes it an error, and the check for a choice next to it is not made either, so it is accepted in the same way. NVC accepts both, and GHDL stops at both. Without `others` the number of elements still has to be that of the slice (LRM 10.5.2.2, 10.6.2.2).
- The assignment to a null slice has no item. A call in an element is executed as for any other slice, so its effects and a refusal because of it stay. An operation or an index in an element that would be an error has no item that shows it, as before.
- A choice that has a static value in the iteration stands in the item as that value, as a range does.
- What is not static stays open. No length is guessed. Where a bound of the slice has no static value the rules of 0074 hold.
- The choice `others` next to another one is locally static only if the index constraint is (LRM 9.3.3.3), so the text does not allow `(1 => a, others => b)` for a slice that depends on a loop parameter. The tool accepts it, as NVC and GHDL do, and the meaning is the same as for a static slice.

Consequences:

- An aggregate for a slice has no conversion around it if its index range is that of the slice. Equal aggregates in two iterations are two expressions, as their subtypes differ.
- Items with a named aggregate for the elements of a slice in a loop change: they had its elements in reverse order.
- Limit: an aggregate as the actual of a parameter that is a slice is not covered.
- Limit: a part of the other direction stays accepted where all slices in the target have static bounds, as in `v(3 downto 2) := (2 to 3 => d(1 downto 0));`, and for a whole object. LRM 9.3.3.3 makes it an error there too. It is not looked for, and the item has the part as it is written. NVC and GHDL accept it and take the elements by position.
- Revert path: the change alters no stored data, so reverting the commits restores the open index ranges, and with them the reversed elements of the inner aggregates.
