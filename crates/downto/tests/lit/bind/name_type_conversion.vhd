-- A type conversion is a type mark applied to an operand (LRM 9.3.6).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 62..66 real -> std.standard.real@type
-- CHECK-NEXT: 90..97 integer -> std.standard.integer@type
-- CHECK-NEXT: 101..108 integer -> std.standard.integer@type
-- CHECK-NEXT: 109..110 r -> work.e(a).r@constant
-- CHECK-NEXT: 128..135 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 139..146 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 147..148 r -> work.e(a).r@constant
-- CHECK-NEXT: 166..170 real -> std.standard.real@type
-- CHECK-NEXT: 174..178 real -> std.standard.real@type
-- CHECK-NEXT: 179..180 i -> work.e(a).i@constant
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  constant r : real := 1.5;
  constant i : integer := integer(r);
  constant n : natural := natural(r);
  constant x : real := real(i);
begin
end architecture;
