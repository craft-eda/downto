# 0072 • The index ranges of values in the word-level stage

Context: helpers such as `function any(d : std_ulogic_vector) return std_ulogic` loop over `d'range`, and a call gives them an operation, a slice or a concatenation. A formal whose subtype leaves the index range open has that of its actual (LRM 5.3.2.2), which the stage knew for a name alone. It refused the loop and every other use of the index range. This form is frequent in real designs ([#370](https://github.com/craft-eda/downto/issues/370)).

Alternatives:

- Execute the bodies of the packages for the index ranges. It needs no table, but the operations stay calls for the consumer (DS-11), and each call would be executed for its bounds alone.
- Give each operation in the items a conversion to its index range. Consumers would see one everywhere, though most take the elements by position.

Decision:

- The stage finds the index range of a value from its expression, by the rules of the LRM for operators, aggregates, literals, conversions and slices, and by the bodies of the bundled packages for the functions of `std_logic_1164` and the packages for numbers. A test compares each of these functions with the evaluation of its body. Another package gives no known index range.
- Two answers other than an index range exist: only the length is known, as where the distance of `shift_right` decides between two; nothing is known. What needs more than the answer is refused.
- A value that a parameter or constant with an open subtype gets is converted to its index range, so that an index in the body means the same in the items.

Consequences:

- An update of a bundled package can change an index range. The test finds that.
- Limits: the packages for fixed-point and floating-point numbers, slices with bounds that are not static although their length is, and sizes that are not static. A function that returns values with different index ranges stays refused.
- Revert path: the change alters no stored data, so reverting the commit restores the refusals.
