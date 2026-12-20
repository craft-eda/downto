-- Every design unit other than a context declaration implicitly has
-- `library std, work; use std.standard.all;` (LRM 13.2).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 103..106 bit -> std.standard.bit@type
-- CHECK-NEXT: 110..114 work -> work@library
-- CHECK-NEXT: 115..116 p -> work.p@package
-- CHECK-NEXT: 117..118 c -> work.p.c@constant
-- CHECK-NEXT: 124..131 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package e.vhd
-- CHECK-NEXT: 28..31 std -> std@library
-- CHECK-NEXT: 32..40 standard -> std.standard@package
-- CHECK-NEXT: 41..44 bit -> std.standard.bit@type
-- FILE: e.vhd
package p is
  constant c : std.standard.bit := std.standard.'1';
end package;
entity e is
  port (x : bit := work.p.c; y : integer := 0);
end entity;
