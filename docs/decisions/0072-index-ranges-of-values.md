# 0072 • The index ranges of values in the word-level stage

Context: helpers such as `function any(d : std_ulogic_vector) return std_ulogic` loop over `d'range`, and a call gives them an operation, a slice or a concatenation. A formal whose subtype leaves the index range open has that of its actual (LRM 5.3.2.2), which the stage knew for a name alone. It refused the loop and every other use of the index range. It also refused a function that returns values with different index ranges, such as a parameter with `63 downto 0` on one path and a bit string literal, which has `0 to 63`, on another ([#370](https://github.com/craft-eda/downto/issues/370)). Both forms are frequent in real designs.

Alternatives:

- Execute the bodies of the packages for the index ranges. It needs no table, but the operations stay calls for the consumer (DS-11), and each call would be executed for its bounds alone.
- Give each operation in the items a conversion to its index range. Consumers would see one everywhere, though most take the elements by position.
- Convert each value that a function returns to the index range of the first. `f(x)'left` would have a wrong value on the other paths.
- Push what uses a result with several index ranges into each of its values. It would lower more, and a chain of such uses multiplies the expressions.

Decision:

- The stage finds the index range of a value from its expression, by the rules of the LRM for operators, aggregates, literals, conversions and slices, and by the bodies of the bundled packages for the functions of `std_logic_1164` and the packages for numbers. A test compares each of these functions with the evaluation of its body. Another package gives no known index range.
- Three answers other than an index range exist: only the length is known, as where the distance of `shift_right` decides between two; the length is known and the values of a function differ; nothing is known. What needs more than the answer is refused.
- A value that a parameter or constant with an open subtype gets is converted to its index range, so that an index in the body means the same in the items.
- A result whose values have the same length and different index ranges is a `select` or `case` whose subtype leaves the index range open. Its elements are taken by position. Any use that depends on the index range is refused at its place, with the reason `unknown`.
- A record or array with an element whose subtype leaves its index range open is joined only if all values have the same index range there. It would need the same rule at each use of the element, for a form that designs hardly have. So no element of a composite value in an item has one of several index ranges.
- An index or slice stands in an item only where the item tells the index range of its prefix: in the subtype of the prefix, or as the bounds of a slice that is the prefix. Else a consumer would have to know what the functions of the packages return. A prefix with an index range that the stage knows gets a conversion to it, and any other is refused.
- Values with different lengths stay refused.

Consequences:

- Consumers can find a `select` or `case` whose subtype leaves the index range open. The format does not change, as the subtype of any value could do that. No index and no slice has such a value as its prefix.
- An index into the result of an operation, as `shift_right(s, n)(1)`, was an item before. It has a conversion now, or is refused where the index range depends on a value.
- An update of a bundled package can change an index range. The test finds that.
- Limits: the packages for fixed-point and floating-point numbers, slices with bounds that are not static although their length is, and sizes that are not static. A use of a result with several index ranges that would be the same for each of them, such as `f(x)(i)` where both have the index `i`, is refused.
- Revert path: the change alters no stored data, so reverting the commits restores the refusals.
