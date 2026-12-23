-- The body of a library package reads the values its declaration was
-- elaborated with: the full declaration of a deferred constant adds a
-- constant of the declaration to an external name (LRM 4.8, 14.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 6
-- CHECK-NEXT:     constant c : integer = 6
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r : integer = 12
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p is
  constant ka : integer := << constant .top.u.c : integer >>;
  constant kd : integer;
end package;
package body p is
  constant kd : integer := << constant .top.u.c : integer >> + ka;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r : integer := work.p.kd;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 6);
  v : entity work.reader;
end architecture;
