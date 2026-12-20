-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- An extended identifier stops at the end of its line.
signal \unfinished : bit;
signal \\ : bit;
signal \a\b : bit;
entity next_unit is end;
-- CHECK: ExtendedIdentifier \unfinished : bit;
-- CHECK: Signal signal
-- CHECK: ExtendedIdentifier \\
-- CHECK: ExtendedIdentifier \a\
-- CHECK-NEXT: Identifier b
-- CHECK: Entity entity
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier next_unit
-- CHECK: error[DT0006]: unterminated extended identifier
-- CHECK-NEXT: error[DT0007]: extended identifier is empty
-- CHECK-NEXT: error[DT0012]: separator required after identifier or abstract literal
-- CHECK-NOT: error
