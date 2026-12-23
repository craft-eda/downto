# 0044 • Element constraints of 'ELEMENT, long attribute chains and dereference prefixes

Context: `'ELEMENT` of a subtype gave the element subtype of the array type definition. It dropped the element constraints that the subtype and the subtypes it names write. An array attribute of `s'element'element` was therefore reported as DT0330 where those constraints define every index range. `subtype s2 is la'element`, with an unconstrained element, was not reported for `s2'length`. An index constraint `(open)` was read as leaving the index ranges undefined even over a mark that defines them, so `d'length` with `subtype d is c(open)(3 downto 0)` and `subtype c is u2(0 to 1)` was DT0330, and `d` was not static. A subtype declared by a chain such as `u3'element'element` was left untyped. Typing, classification and evaluation each walked a chain of `'BASE`, `'SUBTYPE` or `'ELEMENT` attributes recursively, so a long enough chain overflowed the stack. A dereference as an attribute prefix was not classified. The designated subtype of an access type of a package instance was not followed. When a type on a cycle through an incomplete type was the actual of a generic type, the actual took over the DT0306 of the declarations it denotes. The expression inside those declarations was then typed as an error.

Alternatives:

- Evaluate `'ELEMENT` to find its index ranges. Typing does not evaluate, and whether an index range is defined by a constraint does not need its bounds.
- Make every walk over attribute chains iterative and keep typing them at any length. Typing nests in many places besides attribute chains, and the nesting limit of expressions already defers what is deeper than it.

Decision:

- The element subtype of a subtype keeps the element constraints that the subtype and the subtypes it names impose. The outermost constraint gives each index range it writes (LRM 5.3.2.2, 6.3).
- An index constraint `(open)` keeps the index ranges of the subtype its mark denotes, at the outermost level and in element constraints alike (LRM 5.3.2.2). A subtype is fully constrained where every level has its index ranges given, by its own constraint or by a mark below, and every record element is fully constrained, by its declaration, by a record constraint or by one a mark below imposes (LRM 5.1, 5.3.3). A subtype that is not fully constrained is not static (LRM 9.4.2, 9.4.3).
- By default, a fully constrained subtype that `(open)` constrains over a mark whose index ranges are given is as static as its constraints and its mark, as common practice reads it. Read literally, LRM 9.4.2 forms a locally static array subtype only by imposing an index constraint on an unconstrained array type; strict mode reports that reading as DT0913 ([0047](0047-constraints-on-constrained-marks.md)).
- An attribute of an object is fully constrained, and so is its element subtype (LRM 16.2.2, 16.2.3).
- An array attribute of such a subtype is allowed where the constraints define its index ranges, and is DT0330 where they leave one open (LRM 16.2.3). The message calls a subtype that leaves its own index ranges open but constrains something, by a constraint it or a mark writes or by a constrained element subtype, partially constrained, and any other unconstrained (LRM 5.1).
- A subtype declared by a chain of `'ELEMENT`, over a type, a subtype, `'BASE` or an object, is the subtype the chain denotes, so it gets the same reports as the chain written in place. An `'ELEMENT` of `'BASE` is the base type of a composite element subtype at every depth (LRM 5.3.2.1). Typing, the type stage and the static classification apply these rules alike.
- Typing defers a chain of subtype attributes nested more than 120 levels deep as `depth`, as it defers any other expression nested that deep. A deferred chain reports nothing, even where it is illegal, and its class is `unknown`. Evaluation walks `'BASE` and parentheses without recursion.
- A dereference has the designated subtype its access type definition writes (LRM 5.4.1, 9.3.7). For an access type of a package instance, that subtype is classified under the classes of the instance's generics (LRM 9.4.2 c). As an attribute prefix the dereference is as static as that subtype. Where the subtype is not locally static, the prefix is globally static, as it denotes a variable not of an access type (LRM 9.4.3), and its attributes as case choices are DT0386.
- The actual of a generic type reports only the issues inside its own subtype indication, found in one pass over its expressions. Each declaration it denotes reports its own issues where it is typed.

Consequences:

- New fixtures in `exprs/attributes`, `exprs` and `static` give each rule a positive and a negative case. Scaling tests type, classify and evaluate chains of 20 000 attributes on a 2 MiB stack, and count the expressions of a generic type actual visited.
- No existing expectation changes.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
- The number of this record is provisional and is the next free one when it merges.
