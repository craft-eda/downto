# 0040 • Formal subtypes of concurrent instances and early uses of incomplete types

Context: the generic map of a package or subprogram instantiation judged an aggregate with `others` against the subtype the formal has in the instance (0038). The generic and port maps of entity instances, component instances and blocks did not. They replaced a generic type by the base type of its actual only, so they skipped a formal of a generic type, or of a type of a generic package, and the port of such a type left open. Separately, typing reported a type declared by an incomplete type declaration before its full declaration only where it was the type mark of a subtype indication. `a'length` in a range, a qualified expression, a conversion or an alias before the full declaration was accepted.

Alternatives:

- Copy the substitution of package instantiations into the concurrent maps. Two copies of one rule drift apart.
- Report early uses of an incomplete type in name resolution. Resolution does not know which names are type marks of access type definitions, and typing already reports the subtype indications, so each use would need a second exception there.
- Make an alias of an incomplete type an error in both modes. The text forbids it, but common usage accepts it, and the alias denotes the complete type wherever it is used after the full declaration.

Decision:

- One substitution gives the type of a formal in the instance, for subprogram instances and for the generic and port maps of entities, components and blocks. Each generic type becomes the subtype its actual denotes, constraint included, and each type of a generic package that of the instance its actual denotes (LRM 6.5.3, 6.5.5, 6.5.7.2).
- With that subtype, an aggregate with `others` associated in whole needs a fully constrained formal (DT0319; LRM 9.3.3.3 a). A port of mode out, inout, buffer or linkage left without an actual needs one too (DT0367; LRM 6.5.6.3). A formal whose generic type or package has no actual, or one that denotes nothing, is not judged. Nothing more is reported for a missing actual, which is DT0351 already.
- Expression typing reports each other name of a type declared by an incomplete type declaration before its full declaration as DT0306 (LRM 5.4.2). This covers names inside a subprogram body declared before the full declaration, its statements included. Typing keeps reporting the type marks of subtype indications, so no name is reported twice. A constraint or resolution on the designated subtype of an access type is DT0306 too. An expression that holds such a name reports nothing more, as the operations of the type are declared with its full declaration. Name resolution keeps the names inside the full declaration.
- An alias of such a type before its full declaration is the deviation DT0910 of the strict mode table, accepted by default.

Consequences:

- New fixtures in `types/concurrent`, `types` and `types/strict` give each rule a positive and a negative case. Every existing cycle fixture keeps exactly one DT0306.
- A type actual written as a constrained subtype indication, as `bit_vector(0 to 3)`, is a name to the parser. Its formals stayed deferred, in concurrent maps as in package instantiations, until [0039](0039-processes-and-drivers.md) read such a name as the subtype indication it denotes; they are judged now.
- Names resolved without a place, as in a use clause or the entity name of an attribute specification, and the names of an alias of such a type are not checked for an early use (issue #161).
- Revert path: the change adds diagnostics and one strict row and alters no stored data, so reverting the commits restores the earlier behaviour.
- The number of this record is the next free one when it merges.
