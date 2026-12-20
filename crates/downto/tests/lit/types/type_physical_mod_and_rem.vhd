-- The mod and rem operators are predefined for physical types (LRM 9.2.7);
-- the probe shows those of TIME.
-- RUN: downto types --overloads mod t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.r : std.standard.time
-- CHECK-NEXT: overloads "mod"
-- CHECK-NEXT: visible implicit "mod" of std.standard.integer [std.standard.integer, std.standard.integer return std.standard.integer]
-- CHECK-NEXT: visible implicit "mod" of std.standard.time [std.standard.time, std.standard.time return std.standard.time]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant r : time := 7 ns mod 2 ns;
end;
