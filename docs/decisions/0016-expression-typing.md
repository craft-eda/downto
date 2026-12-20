# 0016 • Expression typing and overload resolution by context

Context: the type stage ([0014](0014-type-identity-and-implicit-operations.md)) gives every declaration its type. Every expression of declarations and bodies also needs a type, and every call, operator and enumeration literal needs the one overload it denotes. VHDL resolves overloads by the whole complete context (LRM 12.5): the operands narrow the candidates from below and the required type selects among them from above. Universal literals convert implicitly to the type the context requires (LRM 9.3.6). A string literal takes the array type the context requires (LRM 9.3.2). Name resolution ([0012](0012-resolution-identity.md)) gives each name its candidate declarations without hiding. The type stage hides by profile ([0014](0014-type-identity-and-implicit-operations.md)). The semantic architecture ([0010](0010-semantic-architecture.md)) places value-free typing in `infer`.

Alternatives:

- One query per expression. Salsa would keep a dependency record for each of millions of nodes. Most edits change whole bodies anyway.
- One pass that picks an interpretation bottom-up. It cannot resolve a call by its return type, or a literal by its context.
- Full constraint solving across a body. Its cost is hard to bound, and its failures are hard to explain at one place.
- A query per arena, with two passes per complete context. A bottom-up pass gives each expression its set of possible types. A top-down pass selects one interpretation for the required type, then types the operands with the parameter types it chose.

Decision:

- `infer_arena` types one arena: the declarations of a unit, or one body (a process, a subprogram body, or the concurrent statements of an architecture, block or generate). It reads the resolution of the same arena, the type stage's declaration types and `overloads_at` for hiding. Its result holds a fact per expression: typed with the type, the universal type converted from and how it was interpreted (an overload, index, slice, conversion, qualified expression, element, dereference, attribute or range); deferred with a reason; or an error.
- The bottom-up set of an expression is a list of types plus flags for universal integer, universal real, string literal, aggregate, null or allocator, and unknown. Candidates are the overloads visible at the place, after hiding by profile, with the predefined operations of the universal types for operators. A subprogram and an alias of it are one candidate (LRM 12.4).
- Top-down, the interpretations whose result fits the required type remain. Among several, one wins if it implicitly converts the fewest universal operands, and then if its result needs no conversion. Otherwise the call is ambiguous. Where a context does not determine the type, a case selector or a procedure call statement settles the expression alone. An operand of an expression that has already failed is typed without a required type and reports only its own errors.
- A condition that is not BOOLEAN is converted by a visible `??` (LRM 9.2.9). A discrete range of universal bounds is INTEGER (LRM 5.3.2.2). Conversions accept closely related types: abstract numeric types, and arrays with the same number of dimensions and closely related elements (LRM 9.3.6).
- Unknown is contagious. An expression involving an untyped declaration, an unknown generic type, an aggregate element, a protected method, an external name or a named association whose formal is not a simple name is deferred with a reason and is never diagnosed. Aggregates, most attributes, port and generic maps, statement-level checks and generic substitution stay deferred until later issues type them. Deferred expressions are counted by reason.
- Each root cause gets one diagnostic. An operand that fails or is unknown keeps its parent from being diagnosed. Constraint bounds and secondary units that the type stage already rejects, and expressions that contain a syntax error, are not reported again.
- The work per arena is bounded. Nesting deeper than 120 levels and arenas checking more than twenty million candidates defer the rest with a reason, and nothing panics.

Consequences:

- An edit inside a body retypes that body's expressions alone. An edit to a declaration's initial value retypes its unit's declarations and none of its users.
- `downto exprs` prints every typed expression with its interpretation, and `downto types` reports expression diagnostics.
- New diagnostics: DT0302 (an expression of another type than required), DT0305 (ambiguous), DT0315 (no overload accepts the operands), DT0316 (no such record element), DT0317 (not closely related for a conversion) and DT0318 (a literal not of the required type).
- The index types of array conversions are not compared. For arrays whose index types are INTEGER and an enumeration, NVC 1.23.1 rejects the conversion and GHDL 6.1.0 accepts it, so neither outcome is diagnosed until the owner rules on it.
- Two name resolution gaps are worked around in typing: the matching relations of STD_ULOGIC do not make the operators visible, and a body-only subprogram whose parameter names match a declaration of other parameter types is dropped. Typing adds those candidates back until name resolution lists them itself.
