-- Three library package bodies that wait for each other: px reads the
-- deferred constant of py, whose body reads that of pz, whose body gives
-- its first constant a value and then reads the constant of px. The full
-- declaration py waits for is then elaborated, so py goes on first, then
-- px, then the rest of pz (LRM 4.8, 14.2): every constant has its value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 10
-- CHECK-NEXT:     constant r2 : integer = 6
-- CHECK-NEXT:     constant r3 : integer = 11
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package px is
  constant a : integer := << constant .top.u.c : integer >>;
  constant b : integer;
end package;
package py is
  constant d : integer;
end package;
package pz is
  constant e : integer;
  constant f : integer;
end package;
package body px is
  constant b : integer := work.py.d + a;
end package body;
package body py is
  constant d : integer := work.pz.e + 1;
end package body;
package body pz is
  constant e : integer := work.px.a + 1;
  constant f : integer := work.px.b + 1;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.px.b;
  constant r2 : integer := work.py.d;
  constant r3 : integer := work.pz.f;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
