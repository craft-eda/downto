-- The prefix of a qualified expression is a type mark (LRM 9.3.5); the
-- operand is resolved independently, so a character literal stays
-- overloaded between BIT and CHARACTER until overload resolution.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 91..96 state -> work.e(a).state@type
-- CHECK-NEXT: 100..105 state -> work.e(a).state@type
-- CHECK-NEXT: 107..110 run -> work.e(a).run@literal
-- CHECK-NEXT: 128..131 bit -> std.standard.bit@type
-- CHECK-NEXT: 135..138 bit -> std.standard.bit@type
-- CHECK-NEXT: 140..143 '1' -> overloaded(2)
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type state is (idle, run);
  constant s : state := state'(run);
  constant b : bit := bit'('1');
begin
end architecture;
