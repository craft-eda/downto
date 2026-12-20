-- A range constraint may be a range attribute of an array object
-- (LRM 5.2.1, 16.2.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.c : std.standard.bit_vector(3 downto 0)
-- CHECK-NEXT: subtype work.p.bits : std.standard.integer range c'reverse_range
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : bit_vector(3 downto 0) := x"0";
  subtype bits is integer range c'reverse_range;
end;
