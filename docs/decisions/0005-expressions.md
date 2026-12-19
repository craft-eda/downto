# 0005 • Nested integer expressions

A single application with an atomic argument cannot represent expressions such as widen(read_word(1) + 2). The expected parameter type of widen can determine which read_word result is legal.

Store each initializer in a flat postorder arena. This replaces the unpublished Atom and Initializer enum API with Initializer.nodes, ExprNode and ExprKind. Children have lower indices than parents. Parse flat operator chains iteratively and cap recursive grouping and application nesting at 63 levels (DT0104). A boxed tree would also need to bound recursion during cloning and destruction.

Compute possible interpretations from children, retaining one path and an ambiguity bit per base type. A parent needs the result type of a child, never the number of ways beyond two. This avoids materializing complete combinations of nested calls. Commit navigation and expression decisions in a second pass after the expected type selects one unambiguous interpretation. An eager per-name decision would lose context. The temporary interpretation table belongs to one initializer. Expression.decisions preserves the selected path in syntax order, including universal integers before contextual conversion.

This refines the expression interface from decision 0004 and preserves its rules for type identity. A future extension that distinguishes candidates using more than the result base must revisit the grouping key.
