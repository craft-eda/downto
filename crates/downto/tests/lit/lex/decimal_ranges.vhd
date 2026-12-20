-- RUN: downto lex %s | FileCheck %s
-- A dot is part of a decimal literal only when digits follow it.
type word is array (31 downto 0) of bit;
constant x : word := (0 => '1', 1.5e1 => '0', others => '0');
constant t : time := 10 ns + 2.5 us;
-- CHECK: LeftParen (
-- CHECK-NEXT: DecimalLiteral 31
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Downto downto
-- CHECK: Assign :=
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: LeftParen (
-- CHECK-NEXT: DecimalLiteral 0
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Arrow =>
-- CHECK: DecimalLiteral 1.5e1
-- CHECK: Others others
-- CHECK: DecimalLiteral 10
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier ns
-- CHECK: DecimalLiteral 2.5
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier us
