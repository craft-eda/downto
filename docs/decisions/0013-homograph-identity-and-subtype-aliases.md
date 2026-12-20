# 0013 • Homographs identified by profile, completions as one declaration, and implicit aliases through subtypes

Context: [0012](0012-resolution-identity.md) identifies a declaration by its ordinal among the declarations of its name in its region. Inserting an overload before existing ones therefore renumbers them and every declaration inside them, so users of unchanged declarations see new identities. 0012 also leaves the implicit aliases of an alias of a subtype (LRM 6.6.3 c to e) to the type stage, although finding the base type of a subtype only needs its type mark followed through subtype and alias declarations.

Alternatives:

- Keep ordinals. This is simple, but identities depend on the order of homographs.
- Identify homographs by AST id. This is stable, but it cannot be read in dumps and changes when a declaration moves between files.
- Identify homographs by their resolved profile. This would need types in name resolution.

Decision: a declaration's key holds, in place of the ordinal, its profile as written and its ordinal among the homographs with that profile. The profile is the kind and the final segments of the parameter and result type marks of a subprogram, the signature of an alias, or the type of an enumeration literal, and is empty for other declarations. Descriptions such as `f[2]` still number homographs by position. An alias of a subtype, or of an alias, of an enumeration or physical type brings the literals, units and predefined operations of the base type, which resolution finds by following subtype marks without computing types.

Sources. The rulings that follow GHDL 6.1.0 against NVC 1.23.1 rest on these sentences of IEEE Std 1076-2008, quoted from the 2008 text:

- 6.6.3 c): "If the name denotes an enumeration type or a subtype of an enumeration type, then one implicit alias declaration for each of the literals of the base type immediately follows the alias declaration for the enumeration type".
- 6.6.3 d): "Alternatively, if the name denotes a subtype of a physical type, then one implicit alias declaration for each of the units of the base type immediately follows the alias declaration for the physical type".
- 11.8: "The alternative labels, if any, within an if generate statement or a case generate statement shall all be distinct."

The 1993 text names only enumeration types in the first rule and has no alternative labels. NVC 1.23.1 makes no literals visible through an alias of a subtype and accepts repeated alternative labels; GHDL 6.1.0 follows the 2008 text in both.

Completions. A completion and the declaration it completes are one declaration with one identity:

- An incomplete type and its full type declaration (LRM 5.4.2): the full declaration is the identity. Names of the type before the full declaration denote it, and the package exports it once.
- A deferred constant and its full declaration in the package body (LRM 4.8): the deferred declaration is the identity, because users of the package see only it; names in the package body denote it too.
- A subprogram specification and its body, and a protected type declaration and its body: the specification and the declaration are the identity, as before; a body is not counted as a homograph of its specification.

Consequences:

- Inserting a homograph of another profile leaves the keys of the others and of the declarations inside them unchanged (`inserting_a_homograph_keeps_the_identities_of_the_others`). Homographs of the same written profile, such as a specification and its body, are still numbered in order.
- Two profiles that denote the same types through different spellings are different keys. Such homographs are duplicates or completions, which name resolution reports or pairs separately.
- Subtype aliases make literals visible as GHDL 6.1.0 does; NVC 1.23.1 does not.

This record supersedes the ordinal part of 0012's key and its exclusion of aliases of subtypes.
