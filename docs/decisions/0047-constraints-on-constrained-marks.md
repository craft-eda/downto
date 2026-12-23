# 0047 • Static subtypes formed over constrained marks, and subtypes that denote a base type

Context: by default a subtype formed by an array or record constraint over a mark that is already constrained is as static as its constraint and its mark. Examples are `subtype d is c(open)(3 downto 0)` with `subtype c is u2(0 to 1)`, a record constraint imposed on a record subtype that already constrains an element, and `mem(0 to 3)` where `mem` is an array of `bit_vector(7 downto 0)`. LRM 9.4.2 and 9.4.3 form a static array or record subtype only by imposing a static constraint on an unconstrained type, and LRM 5.1 calls a composite subtype unconstrained only where no constraint applies at any level. So the literal text makes none of these subtypes static, and an attribute of them is no static expression. Strict mode did not report this. Separately, a subtype declared by a chain that ends at `'BASE`, as `subtype x2 is l2'base'element`, lost its meaning where a later declaration or attribute named it. `x2'element` took the element subtype of the declared array definition, not its base type, and `x2(0 to 1)(3 downto 0)` was reported as constraining an element already constrained. `downto types` showed `x2` with the name of the type, as if it were the subtype that the type declaration declares.

Alternatives:

- Report only `(open)` over a constrained mark, the form common tools single out. A record constraint in two steps and an index constraint over a constrained element subtype fall under the same words of LRM 9.4.2 and 9.4.3, so the row would cover part of one reading.
- Make such a subtype globally static under the literal reading. LRM 9.4.3 forms a globally static array or record subtype with the same condition as LRM 9.4.2, so a constant of such a subtype is not globally static either.
- Reclassify in the default classifier with a flag. The default classes would then depend on the mode, which strict mode must not change.
- Show a subtype that denotes a base type by the type's name in the dump. That name denotes the first subtype, which differs from the base type wherever the type declaration constrains something.

Decision:

- Strict mode reclassifies each place that requires a static or locally static expression, and that passes in the default reading, under a reading where an array or record constraint whose mark denotes a subtype that is not unconstrained (LRM 5.1) forms no static subtype. Where that reading falls below the class the place requires, the place is DT0913 (LRM 5.1, 9.4.2, 9.4.3). The reading applies at each level of element constraints, and to objects, aliases and external names of such subtypes. A range constraint is not affected, and an access subtype stays static (LRM 9.4.2). A place that is DT0903 is not reported again.
- The reading runs in its own query, keyed by declaration as the default classification is, and only in strict mode, so the default mode pays nothing for it.
- A subtype without a mark whose base is a declared type is that base type. Its definition has unbounded index ranges, and the base type of each composite element subtype as its element (LRM 5.3.2.1, 5.3.3). Typing, the type stage, the static classification and the dump all read it this way. `downto types` shows it as `T'base` where the declaration of `T` declares a subtype of an anonymous type, and as `T` otherwise.

Consequences:

- New fixtures under `types/strict`, `types` and `exprs/attributes` give each rule a positive and a negative case. No existing expectation changes. The `downto types` line of a subtype that denotes a base type now ends in `'base` where the type declaration constrains something; no fixture checks such a line.
- The corpus and the bundled libraries have no diagnostic in the default mode. Under strict mode the corpus has one DT0913: a generic default `DEFAULT_LANES` of `lane_cfg_array_t(0 to 3)`, whose element is a record with constrained array elements, so the type is partially constrained.
- Limits, which report nothing: a constraint imposed on a subtype written as an attribute, as `t'subtype(open)`, is not judged, and the class an actual of a package or subprogram instance gives its formal generic is the one the default reading gives the actual.
- Supersedes: the statement in [0044](0044-element-constraints-and-attribute-chains.md) that left the strict row for `(open)` over a constrained mark to a later change.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
- The number of this record is provisional and is the next free one when it merges.
