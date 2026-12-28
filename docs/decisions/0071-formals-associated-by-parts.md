# 0071 • Formals associated by their parts and through conversions

Context: a generic or port can be associated by its elements, slices and record elements, and a conversion function or type conversion can stand in the formal part, the actual part or both (LRM 6.5.7.1). Typing checked what the names of record elements show ([0026](0026-concurrent-statements-and-associations.md)). The values of indexes were not known there and nothing checked them later ([#119](https://github.com/craft-eda/downto/issues/119)). Elaboration left such a formal unknown ([0031](0031-root-and-instance-elaboration.md)), and so did the design, whose format has a place for the parts and conversions of a connection ([0059](0059-typed-design-for-consumers.md)). The records say neither in which order the connections stand, nor how a slice of a slice is given, nor what a consumer sees where a component has other index ranges than the entity.

Alternatives:

- One connection for each scalar of the port. It needs no parts of parts, but a memory port of 4,096 words gives a connection for each bit, and what the source associates together is lost.
- One connection for each port, with an aggregate of the actuals. An actual of a port of mode `out` would be an aggregate of names, and a conversion of one part has no place in it.
- Check coverage in typing. It would need the evaluation of every index, and a range that depends on a generic is known only in an instance.
- Give the parts of a component's port as they are written, and let the consumer match them with the entity's. The consumer would need the ports of the component, which a bound instance does not list.

Decision:

- Elaboration checks that the associations of a formal cover each scalar subelement exactly once, with the values of the indexes and slices, for generics and for ports of entities, components and blocks (DT0472). A fault that the names of record elements alone show stays with typing, and elaboration does not repeat it. The first fault of a formal ends its check.
- Several associations of an array with an open index range give it the range from the least to the greatest index value, in the direction of the index subtype (LRM 5.3.2.2 e). So a descending slice of such a formal whose index subtype ascends has the wrong direction (LRM 8.5, DT0406), also where it is the only one. A formal whose only association with such an array is a null slice has no known range, as the text gives none.
- The elements of an array have one subtype. Where the actuals give the elements of an open one different index ranges, that is an error (DT0472), as is a port that is read and driven where the two directions give it different ones. A direction without a conversion gives those of the object that the actual names (LRM 5.3.2.2 e 3). A value gives its elements their index ranges as an object does; one without elements gives none, and those of the other parts stand.
- An open formal takes its index ranges from the conversion that stands in its association, so one that gives none is an error (LRM 5.3.2.2 e, DT0472). A function in a formal part has a single parameter (LRM 6.5.7.1, DT0368); in an actual part a call with several is an expression.
- The design has one connection for each association, those of one port together, in the order of the source. A slice of a slice or an element of a slice is one step.
- The part is that of the port of the design entity. Elements of a component's port are those at the same positions from the left (LRM 9.2.3). A conversion of a part whose index ranges differ between the two takes the value with those of the component, so a type conversion to them stands before it.
- Where a map has a fault, or a part is not known, the port has one connection with an unknown actual. No connection claims part of a port that the rest does not complete.
- A port of mode `inout` or `linkage` that is converted to another type in one part alone is an error of typing (LRM 6.5.7.1, DT0302). With one type on both sides, as `q => low(s)`, a conversion can stand alone. Where the object then has another number of elements than a port with given index ranges, no clause makes it an error, and none says what the direction without a conversion gives, so the design leaves the actual unknown.

Consequences:

- Maps that leave out, repeat or misplace an element of an array, which were accepted, are errors.
- The values and index ranges of generics and ports associated by their parts are known, with all that depends on them.
- Format version 5 of the design has these forms, so it does not change. A consumer that expects one connection for each port finds several.
- Limits: a map of a binding indication that associates parts or has a conversion, parts of a formal whose type is generic, parts of a generic of a package or subprogram instance, and parts of parameters of calls stay unknown. So do open index ranges that only a conversion function of a package instance gives.
- Supersedes the limits of 0026 and 0031 on index values, `others` for parts, and associations by parts and conversions.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
