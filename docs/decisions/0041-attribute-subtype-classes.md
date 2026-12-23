# 0041 • Static classes of subtypes written as attributes

Context: the static classification gave a subtype declared by `'ELEMENT` or `'SUBTYPE`, and an attribute prefix written as `'ELEMENT`, `'SUBTYPE` or `'BASE`, the class `unknown` or `global` whatever the subtype it denotes. An attribute of such a subtype, or of an object of it, was then only globally static, so a case choice as `s2'length` with `subtype s2 is la'element` was reported as DT0386 although the element subtype of `la` is locally static.

Alternatives:

- Keep the subtype `unknown` and only raise the attributes of a chain of attribute names. An object declared with such a subtype would still be global, so `k'length` of `constant k : s2` would keep the false report.
- Classify the attribute by evaluating it. The classification does not evaluate, and the class of a subtype does not need its bounds.

Decision:

- The class of each declaration carries the classes of the element subtypes of the array subtype it declares or has, as deep as the array types nest. The levels are shared: an array type adds one level in front of the levels of its element subtype, and an object or alias keeps the levels of its declared subtype with a note of how its open levels are closed (by the class of its initial value or actual, or by the levels of the aliased object), which is applied as each level is read. Building the levels of a declaration therefore costs one level for an array type and none for an object or alias, whatever the nesting depth; reading a level through `n` attributes costs `n` steps. `'ELEMENT` takes the first of them, `'SUBTYPE` the subtype of the object, constrained as LRM 5.3.2.2 gives a constant, and `'BASE` the base type: locally static for a scalar, access or file type, not fully constrained for an array type, whose element subtype is the base type of a composite element subtype of its array definition, unbounded or constrained, again at every depth, and otherwise the element subtype as written (LRM 5.3.2.1, 9.4.2 f, 16.2.2, 16.2.3).
- These classes apply wherever the subtype appears: as an attribute prefix, as a type mark and as the subtype of a declaration. An element subtype or object subtype that depends on a generic stays globally static, so its attributes as case choices remain DT0386.
- `'BASE` used directly as a type mark, which typing reports as DT0330, is `unknown` and reports nothing more.
- An alias of an object takes, at each level of element subtypes its subtype indication leaves open, the element subtype of the object it denotes (LRM 6.6.2). Each form of name has its own rule, and a form or level that cannot be followed is `unknown`, never a lower class:
  - a declared object, alias, generic, port or parameter: its classification;
  - a slice: the class of its discrete range and of the element subtype of its prefix, with the element subtypes of its prefix (LRM 8.5);
  - an indexed name, and an element of an element: the element subtype of its prefix (LRM 8.4);
  - a slice of a slice: the same rule applied twice;
  - a record element: the subtype of its element declaration where that is fully constrained; otherwise that subtype with the element constraint the record constraint of the record object's declaration gives it, or locally static in a locally static record object (LRM 5.3.3, 8.3); otherwise `unknown`;
  - an external name: the subtype its subtype indication gives where that is fully constrained (LRM 8.7), `unknown` otherwise;
  - a dereference, an attribute name, and a function call (not an object name): `unknown`;
  - when the subtype cannot be followed, the alias's class as an attribute prefix is that of the object where it is known not to be locally static, as for a port of a subtype that is not fully constrained (LRM 9.4.3), and `unknown` otherwise.
- As an attribute prefix, only a declared object or alias name and an attribute name are followed; a slice, indexed name, record element or other name is `unknown`, as before.
- The subtype each attribute of a chain denotes is classified once, so a chain of `n` attributes costs work linear in `n`.

Consequences:

- Five existing fixtures of `static` list the subtype column of a declaration made by `'ELEMENT` or `'SUBTYPE` as `unknown`; it is now `global`, the class the attributes of these declarations already had. Their diagnostics do not change.
- New fixtures give each attribute a locally static and a globally static case.
- Main reports DT0386 for an attribute of an alias whose subtype it does not follow, as `a2'length` with `alias a2 : uu is cg(0 to 1)`, or an alias of a dereference, of an attribute name or of an external name with a locally static or unconstrained subtype indication, because such an alias was a globally static prefix. These reports go: slices and external names are now followed, and the others are `unknown`. No existing fixture expects them.
- A first version followed four levels of element subtypes and made the element of an unbounded array definition's base type the declared element subtype; the levels are now unbounded and the base type follows LRM 5.3.2.1 for both kinds of definition.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier classes.
- The number of this record is provisional and is the next free one when it merges.
- This record refines the sentence of [0038](0038-parenthesised-aggregates.md) that a subtype declared by `'ELEMENT` keeps its globally static attributes: they now have the class of the element subtype, locally static when it is.
