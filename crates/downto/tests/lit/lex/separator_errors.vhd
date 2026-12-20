-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- Identifiers and abstract literals need a separator between them.
constant t : time := 5ns;
constant m : natural := 16#F#1;
signal \a\b : bit;
constant ok : time := 5 ns;
-- CHECK: DecimalLiteral 5
-- CHECK-NEXT: Identifier ns
-- CHECK: BasedLiteral 16#F#
-- CHECK-NEXT: DecimalLiteral 1
-- CHECK: ExtendedIdentifier \a\
-- CHECK-NEXT: Identifier b
-- CHECK: error[DT0012]: separator required after identifier or abstract literal
-- CHECK: error[DT0012]: separator required after identifier or abstract literal
-- CHECK: error[DT0012]: separator required after identifier or abstract literal
-- CHECK-NOT: error
