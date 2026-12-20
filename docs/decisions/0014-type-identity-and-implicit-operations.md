# 0014 • Type identity by declaration and the implicit operations of each type

Context: the type stage ([0010](0010-semantic-architecture.md)) must tell types apart, find the language-defined types, derive the operations each type declares implicitly and hide homographs by profile. The bundled STANDARD does not write out the universal types or any implicit operation ([0009](0009-standard-library-sources.md)), so the analyser derives them. Name resolution identifies declarations by key and leaves hiding by profile to typing ([0012](0012-resolution-identity.md)). [0004](0004-type-identity.md) identified a type by source and name span within one snapshot of the `downto check` subset; that identity cannot name a type seen through a generic package instance and changes when text before the declaration moves.

Alternatives:

- Intern types structurally. Structurally equal declarations would merge, which VHDL forbids.
- Intern types as Salsa values keyed by declaration. This gives cheap comparison but ties identities to a revision and to the database. Values of the type stage would no longer be plain data that the API can return.
- Identify a type by its declaration key from name resolution. The key is stable across unrelated edits, carries the package instance and prints readably.
- Find BOOLEAN, INTEGER and the other language types by name at the use site. A user `integer` would then change the meaning of `**`, and `--std=none` designs could not declare their own.
- Write the implicit operations out as source, in STANDARD and in each user package. This doubles the text to parse and still needs a rule for user types.

Decision:

- A type is `Decl(key)` for a type declaration, with the key of [0012](0012-resolution-identity.md) and [0013](0013-homograph-identity-and-subtype-aliases.md) including the instance, or one of the anonymous universal integer and universal real types. Types are plain values compared by key and are not interned.
- A subtype is a base type, the mark it names, its resolution indication and the shape of its constraint. Constraint expressions stay in the HIR and are not evaluated.
- Language items are the root declarations of the named types in STD.STANDARD, and STD_ULOGIC and STD_ULOGIC_VECTOR in IEEE.STD_LOGIC_1164. They are found by declaration and never by visibility. STANDARD is looked up once per project. An IEEE item is recognised from its own declaration, so designs that do not use IEEE never index it.
- The implicit operations of a type are a function of its class, its element and index types and whether it or its element is a language item, as the specification lists. They are computed on demand per type and are not written as source.
- Hiding by profile is a query over a candidate set at a place. It compares base type profiles and applies the region, explicit-over-implicit and use-clause rules of LRM 12.3 and 12.4. Name resolution collects non-hiding candidate sets with the visibility of each candidate, and the type stage narrows every set of an arena's resolution with the query, once per distinct set, region and number of use clauses of the region before the place; `downto bind` reports the narrowed sets. A non-overloadable declaration is a homograph of each predefined operation of its designator, so a predefined operation declared around the place hides one of an enclosing region or one imported by a use clause. Expression typing will consume the narrowed sets for overload resolution.
- Use clauses follow the three cases of LRM 12.4, quoted from IEEE 1076-2008:
  - a) "A potentially visible declaration is not made directly visible if the place considered is within the immediate scope of a homograph of the declaration."
  - b) "If two potentially visible declarations are homographs and one is explicitly declared and the other is implicitly declared, then the implicit declaration is not made directly visible."
  - c) "Potentially visible declarations that have the same designator and that are not covered by case b) are not made directly visible unless each of them is either an enumeration literal specification or the declaration of a subprogram."

  The query hides by profile, so it sees only subprograms, enumeration literals and predefined operations. Case c) therefore never removes one of them: two explicit homographs imported from different declarations both stay visible, and a call that cannot choose between them is ambiguous where it is made. NVC 1.23.1 and GHDL 6.1.0 both accept such a pair when a named association picks one, and both reject a call that both match.
- A unit reads the types of other units' declarations through a per-declaration query. Edits to initial values and bodies therefore stop at the edited unit.

Consequences:

- Distinct declarations, including the members of distinct package instances, are distinct types. Structurally equal types never merge.
- `--std=none` designs can declare BOOLEAN or INTEGER without becoming the language types. Their relations then have no result type to name.
- Implicit operations cost nothing for types whose operations are never asked for. They print with the type in `downto types`.
- When one use clause makes a non-overloadable declaration potentially visible and another a predefined operation of the same designator, both stay candidates. NVC 1.23.1 accepts the declaration there and GHDL 6.1.0 reports a conflict; the rule waits for a standards ruling.
- Narrowing reads the types of the candidates it compares, so `downto bind` types the declarations of packages whose overloads a design uses. A set that no hiding can change is left untyped.
- Inserting a declaration of the same name and profile before an existing one renumbers its key, as for every declaration ([0013](0013-homograph-identity-and-subtype-aliases.md)).
- An incomplete type declaration and its full declaration have one key, so they are one type.
- Generic types inside an uninstantiated unit are interface types. Substituting actuals is left to a later stage. Until then the members of an instance keep the generic type. That type's class is unknown, so checks that depend on it are skipped and never reported.
- This decision supersedes [0004](0004-type-identity.md) for the type stage. `downto check` keeps 0004's snapshot-local identity for its subset until expression typing replaces it.
