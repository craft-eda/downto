-- A package instance declared in a library package whose actual reads a
-- constant that an external name gives: the instance is elaborated with
-- the library package (LRM 14.4.2.9), so both its constant and the
-- library package constant that reads it have values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r3 : integer = 5
-- CHECK-NEXT:     constant r4 : integer = 5
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package gp is generic (n : integer); constant m : integer := n + 1; end package;
package p is
  constant a : integer := << constant .top.u.c : integer >>;
  package pi is new work.gp generic map (n => a);
  constant x : integer := pi.m;
end package;
entity reader is
end entity;
architecture a of reader is
  constant r3 : integer := work.p.pi.m;
  constant r4 : integer := work.p.x;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
