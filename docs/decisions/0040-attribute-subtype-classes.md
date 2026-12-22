# 0040 • Static classes of subtypes written as attributes

Context: the static classification gave a subtype declared by `'ELEMENT` or `'SUBTYPE`, and an attribute prefix written as `'ELEMENT`, `'SUBTYPE` or `'BASE`, the class `unknown` or `global` whatever the subtype it denotes. An attribute of such a subtype, or of an object of it, was then only globally static, so a case choice as `s2'length` with `subtype s2 is la'element` was reported as DT0386 although the element subtype of `la` is locally static.

Alternatives:

- Keep the subtype `unknown` and only raise the attributes of a chain of attribute names. An object declared with such a subtype would still be global, so `k'length` of `constant k : s2` would keep the false report.
- Classify the attribute by evaluating it. The classification does not evaluate, and the class of a subtype does not need its bounds.

Decision:

- The class of each declaration carries the classes of the element subtypes of the array subtype it declares or has, four levels deep. `'ELEMENT` takes the first of them, `'SUBTYPE` the subtype of the object, constrained as LRM 5.3.2.2 gives a constant, and `'BASE` the base type: locally static for a scalar, access or file type, not fully constrained for an array type, whose element subtype is the one its array definition gives, made a base type again at every depth for a constrained array definition (LRM 5.3.2.1, 9.4.2 f, 16.2.2, 16.2.3).
- These classes apply wherever the subtype appears: as an attribute prefix, as a type mark and as the subtype of a declaration. An element subtype or object subtype that depends on a generic stays globally static, so its attributes as case choices remain DT0386.
- `'BASE` used directly as a type mark, which typing reports as DT0330, is `unknown` and reports nothing more.
- A deeper element subtype than four levels is `unknown`, which reports nothing.

Consequences:

- Five existing fixtures of `static` list the subtype column of a declaration made by `'ELEMENT` or `'SUBTYPE` as `unknown`; it is now `global`, the class the attributes of these declarations already had. Their diagnostics do not change.
- New fixtures give each attribute a locally static and a globally static case.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier classes.
- The number of this record is provisional and is the next free one when it merges.
- This record refines the sentence of [0038](0038-parenthesised-aggregates.md) that a subtype declared by `'ELEMENT` keeps its globally static attributes: they now have the class of the element subtype, locally static when it is.
