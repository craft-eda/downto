# 0044 • Element constraints of 'ELEMENT, long attribute chains and dereference prefixes

Context: `'ELEMENT` of a subtype gave the element subtype of the array type definition. It dropped the element constraints that the subtype and the subtypes it names write. An array attribute of `s'element'element` was therefore reported as DT0330 where those constraints define every index range. `subtype s2 is la'element`, with an unconstrained element, was also not reported for `s2'length`. Typing, classification and evaluation each walked a chain of `'BASE`, `'SUBTYPE` or `'ELEMENT` attributes recursively, so a long enough chain overflowed the stack. A dereference as an attribute prefix was not classified. The designated subtype of an access type of a package instance was not followed. When a type on a cycle through an incomplete type was the actual of a generic type, the actual took over the DT0306 of the declarations it denotes. The expression inside those declarations was then typed as an error.

Alternatives:

- Evaluate `'ELEMENT` to find its index ranges. Typing does not evaluate, and whether an index range is defined by a constraint does not need its bounds.
- Make every walk over attribute chains iterative and keep typing them at any length. Typing nests in many places besides attribute chains, and the nesting limit of expressions already defers what is deeper than it.

Decision:

- The element subtype of a subtype keeps the element constraints that the subtype and the subtypes it names impose. The outermost constraint gives each index range it writes, and `(open)` keeps the range below it (LRM 5.3.2.2, 6.3). An attribute of an object is fully constrained, and so is its element subtype (LRM 16.2.2, 16.2.3). An array attribute of such an element subtype is allowed where the constraints define its index ranges, and is DT0330 where they leave one open (LRM 16.2.3). Typing and the type stage share this rule, and the static classification follows the same constraints.
- Typing defers a chain of subtype attributes nested more than 120 levels deep as `depth`, as it defers any other expression nested that deep. The deferred chain reports nothing and its class is `unknown`. Evaluation walks `'BASE` and parentheses without recursion.
- A dereference has the designated subtype its access type definition writes (LRM 5.4.1, 9.3.7). For an access type of a package instance, that subtype is classified under the classes of the instance's generics (LRM 9.4.2 c). As an attribute prefix the dereference is as static as that subtype. Where the subtype is not locally static, the prefix is globally static, as it denotes a variable not of an access type (LRM 9.4.3). Its attributes as case choices are then DT0386.
- The actual of a generic type reports only the issues inside its own subtype indication. Each declaration it denotes reports its own issues where it is typed.

Consequences:

- New fixtures in `exprs/attributes`, `exprs` and `static` give each rule a positive and a negative case. A scaling test types, classifies and evaluates chains of 20 000 attributes on a 2 MiB stack.
- An illegal chain of attributes deeper than 120 levels is deferred and no longer reported.
- No existing expectation changes.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
- The number of this record is provisional and is the next free one when it merges.
