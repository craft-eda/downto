-- The same declaration made potentially visible by several use clauses is
-- one declaration, not a pair of homographs (LRM 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 80..81 c -> work.p.c@constant
-- CHECK: 101..102 p -> work.p@package
-- CHECK-NEXT: 132..135 bit -> std.standard.bit@type
-- CHECK-NEXT: 139..140 c -> work.p.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
use work.p.all;
use work.p.c;
use work.all;
use p.all;
entity e is
  port (x : bit := c);
end entity;
