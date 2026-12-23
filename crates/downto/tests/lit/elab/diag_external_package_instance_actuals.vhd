-- An actual of a package instance that reads an object elaborated after
-- the instance is DT0465 (LRM 14.2), and the objects of the instance have
-- no value; a value outside the subtype of the formal is reported at the
-- actual (LRM 14.4.2.9, 6.5.6.2), and the objects have no value either.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     constant z : ?
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = -4
-- CHECK-NEXT:     constant c : integer = -4
-- CHECK-NEXT:   b2: block
-- CHECK-NEXT:     constant z : ?
-- CHECK-NEXT:     external constant .top.u.c : integer -> :top:u:c
-- CHECK-NEXT: t.vhd:340..373: error[DT0465]: c at :top:u:c is not yet elaborated where the external name is read during elaboration: it is elaborated after this place (LRM 14.2) (in instance :top)
-- CHECK-NEXT: t.vhd:538..571: error[DT0400]: value -4 is outside the range 0 to 2147483647 of natural (in instance :top:b2)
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
  constant m : integer := n + 1;
end package;
entity top is
end entity;
architecture rtl of top is
begin
  b : block
    package pi is new work.gp generic map (n => << constant .top.u.c : integer >>);
    constant z : integer := pi.m;
  begin
  end block;
  u : entity work.cell generic map (g => -4);
  b2 : block
    package pk is new work.gp generic map (n => << constant .top.u.c : integer >>);
    constant z : integer := pk.m;
  begin
  end block;
end architecture;
