-- A package name is visible right after its identifier (LRM 12.3), so it can
-- prefix expanded names inside its own declaration.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: 57..64 integer -> std.standard.integer@type
-- CHECK-NEXT: 68..69 p -> work.p@package
-- CHECK-NEXT: 70..71 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : integer := 1;
  constant d : integer := p.c;
end package;
