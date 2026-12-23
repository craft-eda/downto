-- Three library packages whose bodies read deferred constants around a
-- ring that does not close through the bodies: each body is elaborated
-- after the body that holds the full declaration it reads (LRM 4.8, 14.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 1041
-- CHECK-NEXT:     constant r2 : integer = 1040
-- CHECK-NEXT:     constant r3 : integer = 104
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
  constant d : integer;
end package;
package p2 is
  constant d : integer;
end package;
package p3 is
  constant d : integer;
end package;
package body p1 is
  constant d : integer := work.p2.d + 1;
end package body;
package body p2 is
  constant d : integer := work.p3.d * 10;
end package body;
package body p3 is
  constant d : integer := work.p1.c1 + 100;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.d;
  constant r2 : integer := work.p2.d;
  constant r3 : integer := work.p3.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
