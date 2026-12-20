-- Visibility starts at the end of the declaration (LRM 12.3), so a constant
-- cannot be used in its own initial value.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: 39..40 c -> unresolved
-- CHECK-NEXT: e.vhd:39..40: error[DT0213]: c is used before its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : integer := c;
end package;
