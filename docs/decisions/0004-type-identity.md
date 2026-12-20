# 0004 • Nominal identity in a binding snapshot

DT-04 must distinguish separately declared types even when they have identical bounds. Structural comparison merges unrelated declarations. A global interner keyed by spelling would conflate libraries and retain state across edits.

For the first nongeneric subset, identify a declared base by its source ID and declaration name span within one Bindings snapshot. Model standard integer explicitly. Carry bounds separately and preserve the base when forming a subtype. Never compare identities across revisions. Generic packages will require declaring instance identity before they are supported.

Use one ordered declaration sequence in the syntax tree. This replaces Unit.constants and ConstantDecl in the unpublished Rust API. Match Declaration.kind against DeclKind::Constant to access its mark and initializer. Host code can inspect Bindings.expressions without parsing CLI output. Unknown type marks now reach binding instead of invalidating a whole syntax unit. No previous decision is superseded.

Superseded for the type stage by [0014](0014-type-identity-and-implicit-operations.md).
