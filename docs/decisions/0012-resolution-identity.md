# 0012 • Declaration identity in name resolution and the boundary with typing

Context: name resolution ([0010](0010-semantic-architecture.md)) must say which declaration every name use denotes. It must keep that answer stable across edits so that users of a package are not re-resolved, and it must stop where types are needed. VHDL hides by profile (LRM 12.3), aliases of types bring implicit aliases of literals and operations (LRM 6.6.3), and an aggregate choice can be either a record element or a value. Each of these needs types.

Alternatives:

- Identify declarations by arena-local index. This is simple, but any insertion renumbers every later declaration and invalidates every user.
- Identify declarations by AST id alone. This is stable under edits elsewhere, but cannot name a declaration seen through a package instance and is not readable in dumps.
- Do profile-based hiding, alias implicits for subtypes and choice classification inside name resolution. This would require resolving type marks to types. That means duplicating the type stage or making resolution depend on it, and typing already depends on resolution.

Decision: a declaration is identified by a key with these parts:
- the arena that holds it (unit or body)
- the path of enclosing region labels and names
- its folded name
- its ordinal among the declarations of that name in its region
- an optional instance, which is the container of a package instance or interface package and its depth

Members seen through an instance carry that instance, so two instances of one package give distinct declarations.

Users depend on the exports of the members they name, kept per member, not on positional tables of other units. Adding an unrelated declaration to a package re-resolves the package and its secondary units, but not units that reach it only through use clauses (`unrelated_declarations_do_not_reresolve_users`). Appending an overload keeps the keys of the existing declarations. Inserting a homograph before existing ones renumbers the later ones, and the printed `[n]` appears or disappears when a name gains or loses homographs.

Resolution stops at these points:
- It collects candidate sets without hiding by profile.
- It treats predefined operations as a non-hiding superset.
- It defers simple-name aggregate choices, suffixes selected from objects and calls, and the object paths of external names.
- It gives implicit aliases for aliases of enumeration and physical types only, not for aliases of subtypes.
- It finds duplicate profiles by comparing the base types its marks denote, following subtype and alias marks, without computing types.

The type stage narrows the candidate sets by hiding, and `downto bind` reports the narrowed sets ([0014](0014-type-identity-and-implicit-operations.md)). Expression typing resolves what was deferred and adds what was left out. Resolution records for typing the place each name was looked up from, the visibility of each candidate there and the declaration each body completes.

Consequences:
- Dumps are readable and stable.
- Ordinary package edits do not ripple to users.
- Instances get the identity the type stage needs, as described in 0010.
- The candidate sets of resolution alone can be larger than the visible set the LRM defines; narrowing removes the hidden homographs before they are reported.
- Two profiles whose marks are different subtypes of one type are duplicates. A mark that is not a name, such as an attribute, is not compared.
- Inserting a homograph before existing ones re-resolves the users of the renumbered declarations.

This record refines 0010 and supersedes no decision. [0013](0013-homograph-identity-and-subtype-aliases.md) supersedes the ordinal in the key and the exclusion of aliases of subtypes.
