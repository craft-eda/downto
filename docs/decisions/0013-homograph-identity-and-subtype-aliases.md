# 0013 • Homographs identified by profile, and implicit aliases through subtypes

Context: [0012](0012-resolution-identity.md) identifies a declaration by its ordinal among the declarations of its name in its region. Inserting an overload before existing ones therefore renumbers them and every declaration inside them, so users of unchanged declarations see new identities. 0012 also leaves the implicit aliases of an alias of a subtype (LRM 6.6.3 c to e) to the type stage, although finding the base type of a subtype only needs its type mark followed through subtype and alias declarations.

Alternatives:

- Keep ordinals. This is simple, but identities depend on the order of homographs.
- Identify homographs by AST id. This is stable, but it cannot be read in dumps and changes when a declaration moves between files.
- Identify homographs by their resolved profile. This would need types in name resolution.

Decision: a declaration's key holds, in place of the ordinal, its profile as written and its ordinal among the homographs with that profile. The profile is the kind and the final segments of the parameter and result type marks of a subprogram, the signature of an alias, or the type of an enumeration literal, and is empty for other declarations. Descriptions such as `f[2]` still number homographs by position. An alias of a subtype, or of an alias, of an enumeration or physical type brings the literals, units and predefined operations of the base type, which resolution finds by following subtype marks without computing types.

Consequences:

- Inserting a homograph of another profile leaves the keys of the others and of the declarations inside them unchanged (`inserting_a_homograph_keeps_the_identities_of_the_others`). Homographs of the same written profile, such as a specification and its body, are still numbered in order.
- Two profiles that denote the same types through different spellings are different keys. Such homographs are duplicates or completions, which name resolution reports or pairs separately.
- Subtype aliases make literals visible as GHDL 6.1.0 does; NVC 1.23.1 does not.

This record supersedes the ordinal part of 0012's key and its exclusion of aliases of subtypes.
