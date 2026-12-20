-- Outside its package a deferred constant is referenced through the package
-- declaration (LRM 4.8).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 83..90 integer -> std.standard.integer@type
-- CHECK-NEXT: work.q package e.vhd
-- CHECK-NEXT: 143..150 integer -> std.standard.integer@type
-- CHECK-NEXT: 154..158 work -> work@library
-- CHECK-NEXT: 159..160 p -> work.p@package
-- CHECK-NEXT: 161..162 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : integer;
end package;
package body p is
  constant c : integer := 5;
end package body;
package q is
  constant d : integer := work.p.c;
end package;
