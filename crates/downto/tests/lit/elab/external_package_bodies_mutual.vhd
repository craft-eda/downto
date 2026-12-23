-- Two library packages whose bodies read each other's constants, each of
-- which reads an external name: a body that reads the declaration of the
-- other package waits for it, elaborated then if it is not yet, as LRM
-- 14.2 lets a body wait for the declarations of the packages it depends
-- on, so each body reads the other's value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 14
-- CHECK-NEXT:     constant r2 : integer = 4
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p1 is
  constant c1 : integer := << constant .top.u.c : integer >>;
  constant c2 : integer;
end package;
package p2 is
  constant c1 : integer := << constant .top.u.c : integer >> + 10;
  constant c2 : integer;
end package;
package body p1 is
  constant c2 : integer := work.p2.c1;
end package body;
package body p2 is
  constant c2 : integer := work.p1.c1;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.c2;
  constant r2 : integer := work.p2.c2;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
