# 0057 • Component aliases, self-instantiation through aliases, and choices in header maps

Context: an alias of a component is legal where a component is named (LRM 6.6.1, 7.3.1, 11.7.1), but it was reported (DT0218). A package that instantiates itself through an alias, an interface package that names the package around it, a generic subprogram instantiated inside itself, and library packages whose bodies instantiate each other were not. In the generic map of a package header a range or expression among the choices of an aggregate could read a generic without a value, and the generic map of a subprogram header was resolved around the subprogram. An attribute specification through an alias of a type, component, subprogram or literal declared elsewhere was accepted. A constant whose declaration does not parse was also reported as one without a value. The index of references was brought up to date at every edit.

Alternatives:

- Resolve a component name through its alias at binding and let the alias disappear. Definition at the instance would then skip the alias the source names, against the rule for every other alias ([0048](0048-language-server-navigation.md)).
- Look for the default entity by the alias's name. LRM 7.3.3 takes the simple name of the component the instance names, and an alias is another name of that component, not another component.
- Report packages that instantiate each other in both modes. LRM 4.9 makes an instance equivalent to a package whose body holds the other's instance, and so on without end, but no sentence of it rejects the declarations. Both packages can be analysed as long as neither is instantiated outside.
- Report a simple name among the choices of an aggregate in a header map as a read of the generic. It can name an element of a record (LRM 9.3.3.1), and the actuals of a header map are not typed.
- Resolve the generic map of a subprogram header around the subprogram, as for an instantiation. It stands in the subprogram's declarative region (LRM 12.1), after the generic list whose names are visible from their declarations on, as in a package header ([0056](0056-header-map-values-self-instances-and-aliased-specifications.md)).
- Update the index of references at each check only for the names an edit changed. The occurrences of each checked file still have to be computed to compare them, which is most of the cost.

Decision:

- One function answers which component a declaration denotes, following aliases, also of a member of a package instance. The name of an alias resolves once, in the uninstantiated text, so each package on the way to the component is then taken as the instance has it: its own instance of a package it declares (LRM 4.9), and the actual of an interface package (LRM 6.5.5), also where the alias names the interface package itself. The result is the key that a selected name through the instance gives, so the two compare equal. Name resolution, typing, elaboration and navigation use it. The name itself denotes the alias, as `downto bind` shows. An alias that denotes no component is DT0218; one whose own name does not resolve, or that lacks the signature an alias of a subprogram needs (LRM 6.6.3), is reported at the alias alone.
- An instance named through an alias takes its default binding by the name of the component (LRM 7.3.3), and a configuration specification or component configuration covers the instances of the component by any of its names (LRM 3.4.3, 7.3.1). Definition at the instance answers the alias and the default entity.
- A package instantiated, or named by an interface package, inside itself through an alias is DT0218 (LRM 4.9, 6.5.5, 6.6.1). A subprogram instantiated inside itself is DT0354 (LRM 4.4), also through an alias: an alias with a signature can name the subprogram of any instantiation (LRM 4.4, 6.6.3).
- Library packages that instantiate each other so that an instance holds another of the same package are the deviation DT0916, accepted by default (LRM 4.9). They are the cycles of one graph of the project's packages, computed once and only in strict mode ([0033](0033-strict-mode.md)).
- The generic map of a subprogram header is resolved inside the subprogram, just after its generic list, and its actuals follow the rules of DT0224. The ranges and expressions among the choices of an aggregate are reads (LRM 9.3.3.3, 14.3.3.1, 14.3.3.2, 14.4.1).
- An attribute specification through an alias of an entity of any class stands in the declarative part that declares the entity (LRM 6.6.1, 7.2, DT0331). For an overloaded designator it decorates the subprograms of its own part, so an alias of a foreign one beside a local one is no error.
- A constant declaration that does not parse gives its syntax error alone, not DT0220 or DT0223.
- Elaboration collects the configuration specifications of a declarative region once, by label and by component, for all its instances.
- `downto types` shows an alias of a slice with the slice's discrete range and what the object gives its elements, and spells the base type of a type that declares a subtype of an anonymous type `T'base` everywhere (LRM 5.3.2.1, 8.5).
- A check notes the files it visits, and the next request for references reads them into the index.

Consequences:

- A design that instantiates components through aliases is accepted. Some designs accepted before are errors in both modes: the forms of DT0218, DT0224, DT0331 and DT0354 above.
- A name in the generic map of a subprogram header that is also a generic of that header denotes the generic, so `n => n` is DT0224 rather than a name of an outer `n`.
- Limits: a simple name as an aggregate choice in a header map, and a cycle of instantiations through a package nested in a unit or through a generic subprogram, report nothing. Where the header that declares an interface package also holds its generic map (LRM 4.7), a component seen through the interface package or an alias of it is the actual's, but a type or constant keeps the interface package's identity: outside, such a type is taken to differ from the actual's (DT0302) and such a constant is unknown.
- Edits cost the same before and after the first request for references. The first such request after edits costs up to one pass over the project.
- Revert path: the change alters no stored data, so reverting the commits restores the earlier behaviour.
