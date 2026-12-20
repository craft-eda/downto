-- RUN: downto lex %s | FileCheck %s
-- A colon replaces both sharps only when it also closes the literal.
constant mask : natural := 16:FF:;
constant frac : real := 2:1.1:E3;
alias hi : bit_vector(1 to 3) is v(1:3);
-- CHECK: Assign :=
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: BasedLiteral 16:FF:
-- CHECK-NEXT: Semicolon ;
-- CHECK: BasedLiteral 2:1.1:E3
-- CHECK: Identifier v
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: DecimalLiteral 1
-- CHECK-NEXT: Colon :
-- CHECK-NEXT: DecimalLiteral 3
-- CHECK-NEXT: RightParen )
