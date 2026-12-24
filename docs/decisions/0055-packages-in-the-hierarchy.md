# 0055 • Packages in the hierarchy, deferred constants and mutual recursion

Context: three places gave a value or a message that depended on something other than the text, or no value where IEEE 1076-2008 gives one.

- A package instance declared in a block was evaluated again only for the actuals of its generic constants, and only its declarations: a generic left to its default, a generic type or package, the body of the instance, and so its deferred constants and functions, stayed unknown. A generic package of a design entity, component or block stayed unknown altogether, with every type seen through it.
- During elaboration a deferred constant had the value of its full declaration only for a library package that is no instance and only where that value was static ([0045](0045-library-package-values-and-external-statics.md)). The constant of a package nested in another was given the value of a constant of the same name in the body around it, which is a wrong value. A package declared in a block, process or generate statement was not elaborated where another arena read it.
- What a procedure does through its calls (whether it waits, reads or assigns signals, holds effects) was a query over the call graph with a fixed starting value on a cycle. Under mutual recursion the first call found depended on which procedure was asked first, so the same source gave different messages in another order of files, declarations or queries.

Alternatives:

- Rewrite an instance into a copy of its uninstantiated package and elaborate the copy. LRM 4.9 defines instances so, but every name use, type identity and diagnostic place would need a second identity.
- Bind the values of the declarations of a generic package as single declarations of the design entity. Constants and subtypes would work; its functions and the instances that take it as an actual would not.
- Pass the environment of the block that declares an instance to every design entity that takes it. Its subprograms could then read that block, but a header would hold all of the block's values, so equal instances would not share their elaboration.
- Elaborate library packages that read a deferred constant by one query per declaration. A cycle of such queries would give results that depend on which is asked first, the defect the third item describes.
- Iterate the summaries of procedures to a fixed point. The sets of effects would be independent of the order, the first call named in a message would not.

Decision:

- Package instances. An instance of a block, a generated block or a process, whose value waits for the hierarchy anywhere, is elaborated where it is declared (14.4.2.9): its generics in turn, each from its actual or default (14.3.3.1 to 14.3.3.3, 14.3.3.5), its declarations in order, the instances declared in it, and then its body. A value static evaluation gave is kept, so a fault is reported once. A fault is reported at the instantiation, with a note at the place in the package.
- Generic packages. The header of a design entity, component or block statement holds, for each generic package, the instance its actual names (6.5.5): by name for an instance of a library that is static, otherwise with its elaborated values. An instance passed on is named through the generic package that denotes it, so a design entity that instantiates itself does not confuse its own instances with those of its parent, and equal headers share their elaboration.
- Subprograms of an instance passed on run with the values of the instance. One that needs a declaration of the block that declares the instance, as when its uninstantiated package or the actual of a generic subprogram is declared there, is not run in another design entity: the call is the warning DT0470 and has no value.
- Packages that are not generic. Their declarations and those of their bodies are elaborated with the block or process that declares them (14.4.2.1), for each block of a generate statement anew (14.5.3).
- Deferred constants. During elaboration a read has the value of the full declaration in the body of the package that declares the constant, found by its declarative region (4.8). A library package with a declaration that reads a deferred constant is listed with those that hold external names and elaborated by the same scheduler. A library instance with such a declaration is elaborated once per project. A read that still finds no value, as on a cycle, is the warning DT0470. Typing and static evaluation keep a deferred constant without a value.
- Effects of procedures. The summary of a procedure visits the procedures it calls depth first, in the order of its calls, each once. The parent relation of 4.3 is the transitive closure of calls, so every procedure reached counts, and the first one named is fixed by the text alone. The strongly connected components of the call graph, found from the calls alone, mark recursion, so no query of a summary depends on itself.

Consequences:

- Values and messages do not depend on the order of files, declarations, names or queries, and an incremental elaboration equals a fresh one (`edits_of_a_generic_package_body_match_a_fresh_elaboration`, `random_call_graphs_summarise_alike_in_any_order`). The work of package instances is linear in their number (`package_instance_work_is_linear`).
- The dump prints a generic package as `?` still, since it is no value.
- Limits, stated in the spec: an instance declared in a subprogram with actuals that are not static is not elaborated; while library packages are elaborated, a deferred constant of a package instance that waits for another package has no value.
- Supersedes the consequence of [0045](0045-library-package-values-and-external-statics.md) that leaves a deferred constant of a package declared in a block without a value, and that of a package instance that is a library unit for deferred constants; external names in the latter stay unbound. Supersedes the iteration of recursive summaries to a fixed point in [0022](0022-sequential-statement-rules.md).
- Revert path: no stored data changes, so reverting the commits restores the earlier behaviour.

Readings where the text is open:

- 4.8 leaves a read of a deferred constant before its full declaration is elaborated undefined. In a block downto gives it the value of the full declaration wherever that has one, in keeping with the reading of 0045 that a full declaration has its value whenever it is read.
- 4.3 does not say which of several calls a message should name; downto names the first in the depth-first order of the calls.
