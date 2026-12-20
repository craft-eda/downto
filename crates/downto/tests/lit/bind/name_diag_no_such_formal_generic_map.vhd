-- The formals of a package instantiation's generic map shall be generics of
-- the uninstantiated package (LRM 4.9, 6.5.7.2); m is not.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package e.vhd
-- CHECK-NEXT: 29..36 natural -> std.standard.natural@subtype
-- CHECK-NEXT: work.ip package instance e.vhd
-- CHECK-NEXT: 70..74 work -> work@library
-- CHECK-NEXT: 75..77 gp -> work.gp@package
-- CHECK-NEXT: 91..92 m -> unresolved
-- CHECK-NEXT: e.vhd:91..92: error[DT0219]: m is not a formal of package work.gp
-- CHECK-NOT: error
-- FILE: e.vhd
package gp is
  generic (n : natural);
end package;
package ip is new work.gp generic map (m => 4);
