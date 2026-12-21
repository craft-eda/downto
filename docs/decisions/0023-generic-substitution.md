# 0023 • Generic packages, subprograms and types by substitution

Context: a package instantiation is equivalent to a generic-mapped package with the generic clause of the uninstantiated package, the instantiation's generic map and the uninstantiated declarations (LRM 4.9). A subprogram instantiation is the analogous copy of an uninstantiated subprogram (LRM 4.4). Inside the copy a generic type denotes the subtype of its actual (LRM 6.5.3), a generic subprogram the subprogram associated with it (LRM 6.5.4, 6.5.6.2), and a generic package the package instance associated with it (LRM 6.5.5). Each instance declares its own types, so two instances with equal actuals still have distinct types. Until now the type stage typed the uninstantiated declarations once and left every generic type seen through an instance of unknown class, so expressions that used them were deferred (`generic`) and subprogram instances were untyped. Generic maps of package and subprogram instantiations were deferred (`association`) and never checked. The IEEE fixed-point and floating-point packages are generic packages, and every design that uses `ieee.fixed_pkg` or `ieee.float_pkg` goes through an instance.

Alternatives:

- Copy and retype the uninstantiated declarations and body per instance. It follows the standard's wording, but types the generic body again for every instance and every use site, and diagnoses defects of the generic body once per instance.
- Keep generic types of unknown class through instances. It is cheap and never wrong, but defers every expression that uses an instance's types, and checks no generic map.
- Type the uninstantiated unit once, and give a declaration seen through an instance its uninstantiated type with the generic types, subprograms and packages replaced by the instance's actuals, computed per declaration when it is asked for.

Decision:

- The uninstantiated package or subprogram is typed once. Its generic types are interface types of no class (LRM 6.5.3).
- `instance_types` is a query per instantiation site: it maps each formal generic of the uninstantiated unit to its actual, a subtype for a generic type and a package instance for a generic package. A formal without an actual, or an interface package with `generic map (<>)`, keeps the formal.
- The type of a declaration through an instance is computed in the declaration type query by substitution: every generic type becomes the subtype of its actual, every type of an interface package the corresponding type of the actual package instance, and every type declared in the uninstantiated package the type of the same declaration in this instance. A subprogram instance has the profile of its uninstantiated subprogram after the same substitution (LRM 4.4). The member keeps the instance in its identity, so the types of two instances stay distinct (LRM 4.9, [0014](0014-type-identity-and-implicit-operations.md)).
- Expression typing checks the generic map of each package and subprogram instantiation against the generic list (LRM 6.5.7.2): the kind of each actual, the type of constant actuals, the conforming subprogram for subprogram actuals and the box default (LRM 4.10, 6.5.6.2), the package of package actuals, missing and repeated associations, and the default of a generic subprogram (LRM 6.5.4). Its diagnostics are DT0350 to DT0354.
- A package or subprogram whose header has both a generic clause and a generic map is its own instance: within it a generic type denotes its actual (LRM 4.7, 6.5.3).
- An uninstantiated subprogram is called only within its own body (LRM 4.2.1). Items of an uninstantiated package are not visible by selection outside it (LRM 4.7), so name resolution reports such a selected name with DT0215.

Consequences:

- Expressions over instance members are typed: the generic deferrals on the corpus drop from 206 to 0, and the declarations left untyped for generic substitution from 13 to 0. A generic type seen through an instance prints as its actual in `downto types`.
- Instantiating a package does not retype its body. On `ieee.fixed_pkg` with a design that uses it, one instance types the bundled generic body once; more instances add only the declarations their uses ask for.
- Generic maps of components, entities and blocks are still deferred (`association`); they need the binding of the instance.
- Through an interface package with `generic map (<>)` a generic type keeps its unknown class, and expressions that depend on it are deferred (`generic`).
- NVC 1.23.1 rejects a positional generic map whose subprogram actual is an operator symbol, and rejects an expanded name of an uninstantiated package inside its own body; GHDL 6.1.0 accepts both, as the text does. GHDL 6.1.0 crashes on a call of an uninstantiated subprogram outside its body, which NVC rejects (LRM 4.2.1). Both tools fail on a predefined attribute as the actual of a generic subprogram, which LRM 6.5.7.2 allows: GHDL rejects it and NVC stops with an internal error. NVC does not substitute the generic types of a generic-mapped package. GHDL 6.1.0 crashes on an `open` actual of a generic type or of a generic subprogram without a default.
