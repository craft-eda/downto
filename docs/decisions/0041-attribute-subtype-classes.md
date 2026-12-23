# 0041 • Static classes of subtypes written as attributes

Context: the static classification gave a subtype declared by `'ELEMENT` or `'SUBTYPE`, and an attribute prefix written as `'ELEMENT`, `'SUBTYPE` or `'BASE`, the class `unknown` or `global` whatever the subtype it denotes. An attribute of such a subtype, or of an object of it, was then only globally static, so a case choice as `s2'length` with `subtype s2 is la'element` was reported as DT0386 although the element subtype of `la` is locally static.

Alternatives:

- Keep the subtype `unknown` and only raise the attributes of a chain of attribute names. An object declared with such a subtype would still be global, so `k'length` of `constant k : s2` would keep the false report.
- Classify the attribute by evaluating it. The classification does not evaluate, and the class of a subtype does not need its bounds.

Decision:

- The class of each declaration carries the classes of the element subtypes of the array subtype it declares or has, as deep as the array types nest. The levels are shared: an array type adds one level in front of the levels of its element subtype, and an object or alias keeps the levels of its declared subtype with a note of how its open levels are closed (by the class of its initial value or actual, or by the levels of the aliased object), which is applied as each level is read. Building the levels of a declaration therefore costs one level for an array type and none for an object or alias, whatever the nesting depth; reading a level through `n` attributes costs `n` steps. An alias seen with the same type mark as the alias or object it denotes shares that object's levels, and an alias of an alias closed by another object reads that object into levels of its own first, so no chain of aliases nests. `'ELEMENT` takes the first of them, `'SUBTYPE` the subtype of the object, constrained as LRM 5.3.2.2 gives a constant, and `'BASE` the base type: locally static for a scalar, access or file type, not fully constrained for an array type, whose element subtype is the base type of a composite element subtype of its array definition, unbounded or constrained, again at every depth, and otherwise the element subtype as written (LRM 5.3.2.1, 9.4.2 f, 16.2.2, 16.2.3).
- These classes apply wherever the subtype appears: as an attribute prefix, as a type mark and as the subtype of a declaration. An element subtype or object subtype that depends on a generic stays globally static, so its attributes as case choices remain DT0386.
- `'BASE` used directly as a type mark, which typing reports as DT0330, is `unknown` and reports nothing more.
- An alias of an object takes, at each level of element subtypes its subtype indication leaves open, the element subtype of the object it denotes (LRM 6.6.2). Where the classifier follows the subtype of the aliased name, the alias has the class of that subtype. An alias whose subtype it does not follow is globally static as an attribute prefix, so its attributes as case choices are reported; this is its class as a prefix, separate from the subtype column, which shows `unknown`. The only exception is an alias of an attribute name, which is `unknown` as a prefix.

  | Form | Followed | Not followed (class as an attribute prefix) |
  |---|---|---|
  | declared object, alias, generic, port, parameter | its classification | `global` |
  | slice | the class of its discrete range and of its prefix's element subtype, with its prefix's element subtypes (LRM 8.5) | `global` |
  | indexed name, element of an element | its prefix's element subtype (LRM 8.4) | `global` |
  | record element | its element declaration where that is fully constrained; with the element constraint of the record constraint in the record object's declaration, in this region; locally static in a locally static record object (LRM 5.3.3, 8.3) | `global` |
  | external name | its fully constrained subtype indication (LRM 8.7); where typing leaves the indication's expressions unvisited, bounded by them (below) | `global` |
  | dereference | the designated subtype the access type definition writes, classified where it is declared, where that is fully constrained (LRM 5.3.2.2, 5.4.1, 9.3.7) | `global` |
  | attribute name (as `S'DELAYED`) | — | `unknown`, as its subtype is that of `S` and may be locally static (LRM 16.2.4); fixtures `diag_static_alias_name_forms.vhd`, `diag_static_alias_unfollowed_forms.vhd` |

  The bound of an external name's indication follows one invariant: a form it does not handle is never `local`, at most `global` where it can never be locally static, and `unknown` where it could be. Names and literals have their class; operators and ranges the least class of their operands (LRM 9.4.2 e, 9.4.3 i); a call or conversion the least class of its actuals and of the function, at most `global` for a function that is not one of LRM 9.4.2 e; a selected name the class of what it names or of its prefix; a bound of `local` is `unknown`.

  The fixture `static/diag_static_alias_generated_forms.vhd` pins the rule for aliases of every form of name over objects of every kind, with and without a subtype indication: each alias whose subtype is not locally static is reported, except an alias of a dereference without a subtype indication. An alias of a dereference, with or without a subtype indication, is illegal, as a dereference is not a static name (LRM 6.6.2 c, 8.1); #170 is to report both forms as plain errors. The fixture's header lists the aliases whose subtype is locally static with the clause that makes it so.
- As an attribute prefix, only a declared object or alias name and an attribute name are followed; a slice, indexed name, record element or other name is `unknown`.
- The subtype each attribute of a chain denotes is classified once, so a chain of `n` attributes costs work linear in `n`.

Consequences:

- Five existing fixtures of `static` list the subtype column of a declaration made by `'ELEMENT` or `'SUBTYPE` as `unknown`; it is now `global`, the class the attributes of these declarations already had. Their diagnostics do not change.
- New fixtures give each attribute a locally static and a globally static case.
- An attribute of an alias whose subtype is locally static is not reported as a case choice: an alias of a slice, an indexed name, an element of an element, a slice of a slice, an alias, a record element of a locally static record object, a dereference of a locally static designated subtype, or an external name with a locally static indication, as `a2'length` with `alias a2 : uu is cg(0 to 1)`. An attribute of an alias of `'DELAYED` is `unknown` and not reported. An attribute of any other alias that is not locally static is reported, except for an alias of a dereference without a subtype indication. Both forms of alias of a dereference, with and without a subtype indication, are illegal (LRM 6.6.2 c, 8.1) and are to be reported as such (#170). No existing fixture expects a report for the locally static ones.
- A first version followed four levels of element subtypes and made the element of an unbounded array definition's base type the declared element subtype; the levels are now unbounded and the base type follows LRM 5.3.2.1 for both kinds of definition.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier classes.
- The number of this record is provisional and is the next free one when it merges.
- This record refines the sentence of [0038](0038-parenthesised-aggregates.md) that a subtype declared by `'ELEMENT` keeps its globally static attributes: they now have the class of the element subtype, locally static when it is.
