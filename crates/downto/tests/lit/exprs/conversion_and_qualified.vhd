-- Abstract numeric types and arrays of the same element type are closely
-- related (LRM 9.3.6); a qualified expression types its operand (LRM
-- 9.3.5).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..39 2.5 : std.standard.real (from universal_real)
-- CHECK-NEXT: 67..77 integer(r) : std.standard.integer conversion
-- CHECK-NEXT: 75..76 r : std.standard.real
-- CHECK-NEXT: 150..156 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 150..151 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 155..156 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 161..165 "01" : std.standard.bit_vector
-- CHECK-NEXT: 184..190 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 184..185 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 189..190 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 195..199 u(v) : work.p.u conversion
-- CHECK-NEXT: 197..198 v : std.standard.bit_vector
-- CHECK-NEXT: 227..238 integer'(3) : std.standard.integer qualified
-- CHECK-NEXT: 235..238 (3) : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 236..237 3 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant r : real := 2.5;
  constant i : integer := integer(r);
  type u is array (natural range <>) of bit;
  constant v : bit_vector(0 to 1) := "01";
  constant w : u(0 to 1) := u(v);
  constant q : integer := integer'(3);
end;
