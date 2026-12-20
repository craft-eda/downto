-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- Malformed decimal literals stay single tokens with a diagnostic.
constant a : natural := 1_000_;
constant b : natural := 1__0;
constant c : natural := 1E-3;
constant d : time := 10ns;
constant e : real := 1.0;
-- CHECK: DecimalLiteral 1_000_
-- CHECK-NEXT: Semicolon ;
-- CHECK: DecimalLiteral 1__0
-- CHECK: DecimalLiteral 1E-3
-- CHECK: DecimalLiteral 10
-- CHECK-NEXT: Identifier ns
-- CHECK: DecimalLiteral 1.0
-- CHECK: error[DT0004]: invalid underscore in literal
-- CHECK: error[DT0004]: invalid underscore in literal
-- CHECK: error[DT0016]: integer literal has a negative exponent
-- CHECK: error[DT0012]: separator required after identifier or abstract literal
-- CHECK-NOT: error
