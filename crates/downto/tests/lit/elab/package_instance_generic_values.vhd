-- The objects of a package instance whose actual reads a generic of the
-- enclosing design entity have the value that actual has in each instance
-- of the entity (LRM 14.4.2.9).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant z : integer = 5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (n : integer);
  constant m : integer := n + 1;
end package;
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  package pi is new work.gp generic map (n => g);
  constant z : integer := pi.m;
begin
end architecture;
entity top is end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
end architecture;
