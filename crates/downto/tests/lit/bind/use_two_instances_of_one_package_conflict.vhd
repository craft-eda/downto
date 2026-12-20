-- A constant seen through two instances of one generic package is two
-- declarations; use clauses naming both instances make neither visible
-- (LRM 4.9, 12.4).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture e.vhd
-- CHECK-NEXT: 253..254 e -> work.e@entity
-- CHECK-NEXT: 273..280 integer -> std.standard.integer@type
-- CHECK-NEXT: 284..285 k -> unresolved
-- CHECK: e.vhd:284..285: error[DT0207]: k is ambiguous: use clauses make constant work.i1.k and constant work.i2.k visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package gp is
  generic (n : integer);
  constant k : integer := n;
end package;
package i1 is new work.gp generic map (n => 1);
package i2 is new work.gp generic map (n => 2);
use work.i1.all;
use work.i2.all;
entity e is
end entity;
architecture a of e is
  constant c : integer := k;
begin
end architecture;
