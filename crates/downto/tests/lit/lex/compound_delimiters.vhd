-- RUN: downto lex %s | FileCheck %s
-- Arrow, power, assignment and box in declarations and aggregates.
type mem is array (natural range <>) of word;
variable m : mem(0 to 2**AW-1) := (others => (others => '0'));
constant k : integer := 2**3**1;
x := a&b;
-- CHECK: Range range
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Box <>
-- CHECK: DecimalLiteral 2
-- CHECK-NEXT: Power **
-- CHECK-NEXT: Identifier AW
-- CHECK-NEXT: Minus -
-- CHECK-NEXT: DecimalLiteral 1
-- CHECK: Assign :=
-- CHECK: Others others
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Arrow =>
-- CHECK: Power **
-- CHECK-NEXT: DecimalLiteral 3
-- CHECK-NEXT: Power **
-- CHECK: Identifier a
-- CHECK-NEXT: Ampersand &
-- CHECK-NEXT: Identifier b
