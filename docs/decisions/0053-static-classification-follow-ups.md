# 0053 • Constraints in two steps, base record types, parts of objects as prefixes, and static alias names

Context: several readings of the static classification and of fully constrained subtypes fell short of IEEE 1076-2008.

- `subtype p is u2(open)(3 downto 0)` constrains only the element of an unbounded array type. The classifier marked it as open in both its index ranges and its element, so `p(0 to 1)` was not fully constrained and its `'LENGTH` was reported as a choice that is not locally static. LRM 5.3.2.2 and 6.3 keep the element constraint, and the later index constraint gives the index range, so by LRM 5.1 the subtype is fully constrained.
- A record constraint over a record subtype that constrains the same element started from the element's declaration, not from what the mark imposes, so `r1(f(0 to 1))` with `subtype r1 is rr(f(open)(3 downto 0))` stayed open. An element the record constraint did not name was taken as closed wherever the mark named it at all, even where the mark left part of it open.
- A record type definition with an element of a constrained composite subtype defines an anonymous record type whose elements are of the base types (LRM 5.3.3). Its base type, as `ar'base'element` denotes it, was classified as the declared subtype.
- The type stage replaced the constraints of a type mark written as an attribute with the constraint written after it, so `ul'element(open)(3 downto 0)` lost the index range of `ul'element` and its `'LENGTH` was reported (DT0330).
- The expressions of the subtype indication of an external name are typed apart from those of the arena. The classifier did not read that typing and bounded them by their syntactic form, so a locally static bound such as `ca(1)` was `unknown`.
- An element, a slice or a record element of an object as an attribute prefix was `unknown`, although each is an object of its own subtype (LRM 6.4.1, 8.3 to 8.5) and so an object name for LRM 9.4.2 f and a prefix appropriate for a globally static attribute where its object is (LRM 9.4.3).
- The test of fully constrained subtypes for open ports, aggregates with `others` and allocators gave up on element and record constraints, so a partially constrained subtype such as `ok(0 to 1)(open)` passed DT0367, DT0319 and DT0320 (LRM 5.1, 6.5.6.3, 9.3.3.3, 9.3.7).
- An object alias of a dereference, or of a name with an index that is not static, was accepted. LRM 6.6.2 c requires a static name, and LRM 8.1 makes neither one. Read literally, LRM 8.1 also excludes a simple or selected name that denotes an object of an access type or a protected type; common practice accepts such aliases.
- The explanation of a strict report named a constant as not locally static even where the place requires only a static expression.

Alternatives:

- Track open index ranges and open elements of each element separately in the classifier's own shapes for record constraints in two steps. Reading the record element subtype through the constraints the type stage records, as `A'ELEMENT` already does for arrays, reuses one walk and keeps one source for both questions.
- Classify an alias whose name is not a static name as `unknown`, so that its uses report nothing. That changes the class lines of existing fixtures beyond what the text requires; the alias is reported, and its uses keep the classes they had.
- Report an alias of an object of an access or protected type as an error in both modes. Common practice accepts it, so it is a row of the strict mode table instead.

Decision:

- `(open)` with an element constraint over a mark that leaves its index ranges open leaves only the index ranges open. Below the outermost level, `(open)` over an element whose index ranges are open leaves the subtype partially constrained, as `u3(0 to 1)(open)(3 downto 0)` (LRM 5.1). A record constraint imposed on a record subtype adds to the record constraints the mark imposes on the same element, and an element it does not name is fully constrained only where the mark's constraints make it so; both are read from the subtype of the record element with those constraints imposed (LRM 5.1, 5.3.3, 6.3).
- The base type of a record type is fully constrained only where the base type of each composite element is (LRM 5.3.3).
- The type stage imposes a constraint on the constraints of an attribute type mark instead of replacing them; `(open)` keeps their index ranges (LRM 5.3.2.2, 6.3, 16.2.3).
- The classifier reads the typing of expressions within external names where the arena's facts have none (LRM 8.7).
- An indexed name, a slice name or a selected name of a record element as an attribute prefix is locally static where its subtype is, globally static where the object it is part of is an appropriate prefix, and `unknown` otherwise (LRM 6.4.1, 8.3 to 8.5, 9.4.2 f, g, 9.4.3).
- A subtype is fully constrained where its index ranges are given and its element and record element subtypes, with the constraints imposed on them, are fully constrained in turn; DT0367, DT0319 and DT0320 use this test.
- An object alias whose name is a dereference, explicit or through a prefix of an access type, or that has an index expression or discrete range that is certainly not static, is DT0333 at the name in both modes (LRM 6.6.2 c, 8.1). The report leaves the typing and the class of the name as they were. An object alias whose name is a simple or selected name of an object of an access or protected type is the deviation DT0914, accepted by default and an error under `--strict`.
- The explanation names a constant as not locally static where a locally static expression is required and as not static where a static one is (LRM 9.4.1).

Consequences:

- New fixtures under `static`, `types`, `types/strict`, `types/concurrent` and `exprs` give each rule a negative and a positive case. Existing expectations change where the text requires: the new DT0333 lines of four `static` alias fixtures, the classes of `cg(1)'length`, `cg(0 to 1)'length` and `r.f'length` as attribute prefixes, the DT0367 of a port of subtype `ok(0 to 1)(open)` left open, and the wording of one DT0913 explanation.
- The corpus and the bundled libraries have no diagnostic in the default mode. The static dumps of six corpus designs classify parts of objects as prefixes, and one strict explanation of the corpus changes its wording.
- Limits, which report nothing: an index expression or discrete range of an alias name is judged by the forms that are certainly not static (a variable, a signal, a file, a loop parameter, an object of a subprogram, a call of an impure function, a dynamic attribute), not by the full classification, so a constant that is not static for another reason does not make the name reported; the uses of an alias of a dereference keep their classes, so an attribute of one that is only globally static is still reported as a choice; evaluation does not evaluate a subtype written as an attribute, so `xs'length` above has no value yet; a subtype whose class is `unknown` is still a globally static prefix.
- Revert path: the change alters no stored data, so reverting the commit restores the earlier behaviour.
- The number of this record is provisional and is the next free one when it merges.
