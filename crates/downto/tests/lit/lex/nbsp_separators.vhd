-- RUN: downto lex %s | FileCheck %s
-- No-break space (U+00A0) and form feed are separators.
signal a: bit;
-- CHECK: Signal signal
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier a
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Colon :
-- CHECK-NOT: Invalid
