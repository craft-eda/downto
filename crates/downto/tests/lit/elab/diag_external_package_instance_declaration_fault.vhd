-- A package instance in a block whose actual reads an external name is
-- elaborated with the value of the actual there (LRM 14.4.2.9): a constant
-- of the package declaration outside its subtype with that value is DT0400
-- at the instantiation, with a note in the package, and an actual outside
-- the subtype of its formal is DT0400 at the actual.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   g1(1): for generate
-- CHECK-NEXT:     constant i : integer = 1
-- CHECK-NEXT:     constant z : ?
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant z : ?
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT: t.vhd:406..443: error[DT0400]: value -1 is outside the range 0 to 2147483647 of natural (in instance :top:g1(1))
-- CHECK-NEXT: t.vhd:538..545: error[DT0400]: value -6 is outside the range 0 to 2147483647 of natural (in instance :top:b)
-- CHECK-NEXT: t.vhd:201..207: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package gp is
  generic (n : natural);
  constant m : natural := n - 10;
end package;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  g1 : for i in 1 to 1 generate
    package pi is new work.gp generic map (n => << constant .top.u.c : integer >> - 5);
    constant z : integer := pi.m;
  begin
  end generate;
  b : block
    package pj is new work.gp generic map (n => << constant .top.u.c : integer >>);
    constant z : integer := pj.m;
  begin
  end block;
end architecture;
