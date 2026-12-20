-- A local declaration hides a declaration made visible by the implicit use
-- clause (LRM 12.4); the expanded name still reaches std.standard.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 60..67 integer -> work.p.integer@type
-- CHECK-NEXT: 89..92 std -> std@library
-- CHECK-NEXT: 93..101 standard -> std.standard@package
-- CHECK-NEXT: 102..109 integer -> std.standard.integer@type
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  type integer is range 0 to 9;
  constant a : integer := 1;
  constant b : std.standard.integer := 2;
end package;
