-- Every design unit implicitly has library std, work and use std.standard.all
-- (LRM 13.2), so both library names prefix expanded names.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..31 std -> std@library
-- CHECK-NEXT: 32..40 standard -> std.standard@package
-- CHECK-NEXT: 41..48 integer -> std.standard.integer@type
-- CHECK-NEXT: work.q package e.vhd
-- CHECK-NEXT: 96..103 integer -> std.standard.integer@type
-- CHECK-NEXT: 107..111 work -> work@library
-- CHECK-NEXT: 112..113 p -> work.p@package
-- CHECK-NEXT: 114..115 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : std.standard.integer := 1;
end package;
package q is
  constant d : integer := work.p.c;
end package;
