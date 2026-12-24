# 0056 • Values in package header maps, self-instantiation, constants without a value, and specifications through aliases

Context: five gaps in declaration checks. The default of a subprogram parameter that legally names a deferred constant was DT0213 in a package body nested two levels deep, and in an architecture's body of a package its entity declares. The generic map of a package header could give a generic its own value. A package that instantiates itself in its body, and a constant without a value outside a package declaration, were not reported. Two specifications of one attribute for one entity were reported through an alias of an object, but not through an alias of a type, subprogram or other entity. The check of early names of deferred constants ([0054](0054-header-maps-deferred-constants-and-incomplete-uses.md)) also cost every unit two queries.

Alternatives:

- Resolve an actual of a package header's map in the region around the package, as for a block, so that `k => k` names an outer `k`. LRM 6.5.7.2 associates the actuals with the formals of the same header, whose scope begins at their declarations (LRM 12.2), and nothing in the text takes the map out of the package's region.
- Report every name of a generic without a value in such a map. The right operand of a short-circuit operator may not be evaluated and the prefix of an attribute name is not read, so only certain reads are errors.
- Report an actual that names a later generic type, subprogram or package. LRM 14.3.2 lets a generic be referenced once its clause is elaborated, and such a name does denote something in the end; the text is open.
- Leave self-instantiation to the instances of the package. LRM 4.9 makes the instance inside the package equivalent to a package with the same text, so the declaration itself has no meaning.
- Keep the names of deferred constants in queries of their own. Each query costs every design unit an execution, also in the units that have none.

Decision:

- A nested package body sees the declaration it completes in every region that its own region continues: at any depth of package bodies, and in the entity of an architecture (LRM 4.8, 12.1). So does a protected type body; one in an architecture, for a declaration of the entity, is still misplaced (DT0220), but the names it uses are not reported again.
- In the generic map of a package header, an actual that certainly reads the generic it is associated with, or one later in the generic clause, is DT0224 (LRM 14.3.3.1, 14.3.3.2, 14.4.1). So is a generic type, subprogram or package associated with itself, directly or through others of the header, reported once per cycle (LRM 6.5.7.2).
- A package instantiation inside the declaration or body of the package it instantiates is DT0218 (LRM 4.9), unless the unit names itself through its library, which is DT0211 already.
- A constant declaration without a value outside a package declaration is DT0223 (LRM 6.4.2.2).
- An attribute specification through an alias of any named entity decorates that entity, so a second one for the attribute is DT0331 (LRM 6.6.1, 7.2).
- The unit index records the names of the constants each unit declares without a value, found on the walk it makes over the unit anyway. The check of early names reads them first, so a unit without such a constant, whose package or entity has none either, stops there; the two queries are gone.

Consequences:

- An edit that adds, removes or renames a constant without a value changes the summary of its unit, and what reads that summary runs again; other edits of declarations do not.
- All five are errors in both modes, so the strict mode table does not change.
- A generic map in the header of a subprogram is still resolved in the region around the subprogram, and an attribute specification through an alias of a type or subprogram declared elsewhere is still accepted; both are left open.
- Two packages whose bodies instantiate each other are not reported.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
