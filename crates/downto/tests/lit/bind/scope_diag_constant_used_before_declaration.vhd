-- A declaration is visible only from the end of the declaration (LRM 12.3), so
-- a constant cannot be referenced earlier in the same region.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: 39..40 b -> unresolved
-- CHECK-NEXT: 57..64 integer -> std.standard.integer@type
-- CHECK-NEXT: e.vhd:39..40: error[DT0213]: b is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant a : integer := b;
  constant b : integer := 1;
end package;
