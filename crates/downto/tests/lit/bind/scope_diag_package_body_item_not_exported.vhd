-- Declarations in a package body are not visible outside it (LRM 4.8), so an
-- expanded name through the package does not find them.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 93..100 integer -> std.standard.integer@type
-- CHECK-NEXT: work.q package e.vhd
-- CHECK-NEXT: 153..160 integer -> std.standard.integer@type
-- CHECK-NEXT: 164..168 work -> work@library
-- CHECK-NEXT: 169..170 p -> work.p@package
-- CHECK-NEXT: 171..177 hidden -> unresolved
-- CHECK-NEXT: e.vhd:171..177: error[DT0214]: hidden is not declared in package work.p
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : integer := 1;
end package;
package body p is
  constant hidden : integer := 2;
end package body;
package q is
  constant d : integer := work.p.hidden;
end package;
