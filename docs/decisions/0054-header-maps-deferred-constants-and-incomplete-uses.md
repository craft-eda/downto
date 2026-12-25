# 0054 • Package header maps, early names of deferred constants, and early uses of incomplete types

Context: four gaps in name resolution and typing. The generic map of a package header was resolved at the end of a library package, and in the region around a nested one, so the use clauses and declarations of the package's declarative part were taken to be in effect there, and the relation of units that name each other read every use clause of the root region as in effect in the header. A name of a deferred constant before its full declaration was accepted anywhere. An attribute specification that names an incomplete type before its full declaration, and a name of an alias of such a type there, were not reported, and a specification that named such a type after its full declaration decorated it twice.

Alternatives:

- Keep resolving a header map at the end of the package. LRM 4.7 places the header before the declarative part, and LRM 12.2 and 12.4 start the scope of a declaration and of a declarative use clause at the item itself.
- Report every name of a deferred constant that LRM 4.8 excludes as an error. Both reference tools accept such a name in the default of a formal generic and as the prefix of an attribute name, and an attribute specification can decorate a deferred constant only inside the package declaration (LRM 7.2), where LRM 4.8 already applies; common practice accepts all three.
- Accept names of a deferred constant inside subprogram and protected method bodies of the package body. LRM 4.8 makes no exception for them, established practice is divided, and neither the corpus nor the bundled libraries contain one.
- Make the attribute specification of an incomplete type an error by default. Both reference tools accept it.

Decision:

- The generic map of a package header, of a library package or of a nested one, is resolved just after the package's generic list (LRM 4.7, 12.2, 12.4): the package's own generics and the declarations and use clauses before the header are in effect there, and a declaration of the declarative part named there is DT0213. The relation of units that name each other reads the map at that place, so a use clause of the declarative part no longer gives the package an edge for a name in its header.
- Inside the package declaration of a deferred constant, and inside its package body before the end of the full declaration, a name of the constant outside the default of a component generic or port or of a subprogram parameter is DT0222 (LRM 4.8), the bodies of subprograms and protected methods and nested package bodies included, and a simple name that typing resolves as a choice of an array aggregate too. Only the package body holds the full declaration; a constant of the same name in a region inside it is another constant. A name of the constant in a package body without a full declaration is not reported again beside DT0220. A name of it in the default of a formal generic, as the prefix of an attribute name or as an entity designator of an attribute specification is the deviation DT0915, accepted by default.
- An attribute specification whose entity designator names an incomplete type before its full declaration, itself or through an alias (LRM 6.6.1), joins the deviation DT0910 of an alias of such a type (LRM 5.4.2, 7.2), accepted by default; one row covers both, as each names the type before its full declaration in a form common practice accepts. A name of an alias of such a type before the full declaration, other than as the type mark of the designated subtype of an access type, is DT0306, as the name of the type is (LRM 5.4.2, 6.6.1). An entity designator names an incomplete type and its full declaration as one entity.

Consequences:

- New fixtures under `bind`, `bind/strict`, `types`, `types/strict` and `static` give each rule a positive and a negative case; no existing expectation changes. The second generator of the incremental tests now writes header generic maps of library and nested packages.
- The corpus and the bundled libraries have no diagnostic in the default mode.
- The text leaves open whether an entity designator of an attribute specification is a use of the name it designates; downto reads it as one for both rules, and reports only under `--strict`.
- An alias of a component declaration named in a configuration specification or a component instantiation is legal by LRM 6.6.1 and 7.3.1; binding, typing, elaboration and navigation follow it by [0057](0057-component-aliases-self-instances-and-header-map-choices.md).
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
- The number of this record is provisional and is the next free one when it merges.
