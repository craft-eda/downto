# 0041 • Static classes of subtypes written as attributes

Context: the static classification gave a subtype declared by `'ELEMENT` or `'SUBTYPE`, and an attribute prefix written as `'ELEMENT`, `'SUBTYPE` or `'BASE`, the class `unknown` or `global` whatever the subtype it denotes. An attribute of such a subtype, or of an object of it, was then only globally static, so a case choice as `s2'length` with `subtype s2 is la'element` was reported as DT0386 although the element subtype of `la` is locally static.

Alternatives:

- Keep the subtype `unknown` and only raise the attributes of a chain of attribute names. An object declared with such a subtype would still be global, so `k'length` of `constant k : s2` would keep the false report.
- Classify the attribute by evaluating it. The classification does not evaluate, and the class of a subtype does not need its bounds.

Decision:

- The class of each declaration carries the classes of the element subtypes of the array subtype it declares or has, as deep as the array types nest. The levels are shared: an array type adds one level in front of the levels of its element subtype, and an object or alias keeps the levels of its declared subtype with a note of how its open levels are closed (by the class of its initial value or actual, or by the levels of the aliased object), which is applied as each level is read. Building the levels of a declaration therefore costs one level for an array type and none for an object or alias, whatever the nesting depth; reading a level through `n` attributes costs `n` steps. An alias seen with the same type mark as the alias or object it denotes shares that object's levels, so a chain of such aliases does not nest. `'ELEMENT` takes the first of them, `'SUBTYPE` the subtype of the object, constrained as LRM 5.3.2.2 gives a constant, and `'BASE` the base type: locally static for a scalar, access or file type, not fully constrained for an array type, whose element subtype is the base type of a composite element subtype of its array definition, unbounded or constrained, again at every depth, and otherwise the element subtype as written (LRM 5.3.2.1, 9.4.2 f, 16.2.2, 16.2.3).
- These classes apply wherever the subtype appears: as an attribute prefix, as a type mark and as the subtype of a declaration. An element subtype or object subtype that depends on a generic stays globally static, so its attributes as case choices remain DT0386.
- `'BASE` used directly as a type mark, which typing reports as DT0330, is `unknown` and reports nothing more.
- An alias of an object takes, at each level of element subtypes its subtype indication leaves open, the element subtype of the object it denotes (LRM 6.6.2). Each form of name has a rule with three outcomes: (a) where its subtype is followed, the class of that subtype; (b) where it is not followed but can never be locally static, `global` as an attribute prefix; (c) `unknown` only where it could be locally static but that cannot be shown. No form gets a lower class than the text gives, and none loses a report that the text supports.

  | Form | (a) followed | (b) never locally static: `global` | (c) `unknown` |
  |---|---|---|---|
  | declared object, alias, generic, port, parameter | its classification | an interface object of a subtype that is not fully constrained (LRM 5.3.2.2, 9.4.3) | as its declaration |
  | slice | the class of its discrete range and of its prefix's element subtype, with its prefix's element subtypes (LRM 8.5) | where the prefix's element is not followed and the prefix can never be locally static | otherwise |
  | indexed name, element of an element | its prefix's element subtype (LRM 8.4) | as for a slice | otherwise |
  | record element | its element declaration where that is fully constrained; otherwise with the element constraint of the record constraint in the declaration of the record object, in this region; or locally static in a locally static record object (LRM 5.3.3, 8.3) | an element of a port or generic of an unconstrained record type, constrained by the actual (LRM 5.3.2.2, 9.4.3 c); the only open element of an object of an unconstrained record type whose initial value is not locally static | an element whose record constraint is in another region or in a named subtype, or one of several open elements |
  | external name | its fully constrained subtype indication (LRM 8.7) | an indication that is not fully constrained, which takes the object's index ranges at elaboration (LRM 8.7, 6.6.2); an indication with an operand that is not locally static, whose expressions typing does not visit | an indication of locally static operands combined by an operator |
  | dereference | a designated subtype that is a fully constrained type mark | a designated subtype that is not fully constrained, constrained by the allocator (LRM 5.3.2.2, 9.3.7) | a designated subtype with a constraint |
  | attribute name (as `'DELAYED`), function call (no object name) | — | — | always |

  Fixtures: `static/diag_static_alias_name_forms.vhd` pins each form; `static/diag_static_alias_unfollowed_forms.vhd` sets the seven shapes of (b) beside the seven shapes that main reports falsely.
- As an attribute prefix, only a declared object or alias name and an attribute name are followed; a slice, indexed name, record element or other name is `unknown`, as before.
- The subtype each attribute of a chain denotes is classified once, so a chain of `n` attributes costs work linear in `n`.

Consequences:

- Five existing fixtures of `static` list the subtype column of a declaration made by `'ELEMENT` or `'SUBTYPE` as `unknown`; it is now `global`, the class the attributes of these declarations already had. Their diagnostics do not change.
- New fixtures give each attribute a locally static and a globally static case.
- Main reports DT0386 for an attribute of an alias whose subtype it does not follow, as `a2'length` with `alias a2 : uu is cg(0 to 1)`, because such an alias was a globally static prefix. That is false where the subtype is locally static: a slice, an indexed name, an element of an element, a slice of a slice, an alias of an alias, an external name with a locally static indication. These reports go: slices, indexed names, aliases of aliases and external names with a locally static indication are now followed, and `'DELAYED` is `unknown`. Main's reports for forms that can never be locally static (case b) stay. No existing fixture expects the removed ones.
- A first version followed four levels of element subtypes and made the element of an unbounded array definition's base type the declared element subtype; the levels are now unbounded and the base type follows LRM 5.3.2.1 for both kinds of definition.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier classes.
- The number of this record is provisional and is the next free one when it merges.
- This record refines the sentence of [0038](0038-parenthesised-aggregates.md) that a subtype declared by `'ELEMENT` keeps its globally static attributes: they now have the class of the element subtype, locally static when it is.
