-- A function of a library package body reads the deferred constants of
-- packages q and q2, then, under a condition on their sum that does not
-- hold, a constant of package t, whose declaration reads a constant of
-- the body of p declared after the call. The condition decides on the
-- values lacking, so t is not needed by the call: no cycle of packages is
-- met and both constants have their values (LRM 4.8, 14.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 19
-- CHECK-NEXT:     constant r2 : integer = 9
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
  constant pa : integer := << constant .top.u.c : integer >>;
  constant s : integer;
  constant late : integer;
end package;
package q is
  constant b : integer;
end package;
package body q is
  constant b : integer := work.p.pa + 1;
end package body;
package q2 is
  constant b : integer;
end package;
package body q2 is
  constant b : integer := work.p.pa + 10;
end package body;
package t is
  constant e : integer := work.p.late + 1;
end package;
package body p is
  function g return integer is
    variable v : integer := 0;
  begin
    v := work.q.b + work.q2.b;
    if v > 100 then
      v := work.t.e;
    end if;
    return v;
  end function;
  constant s : integer := g;
  constant late : integer := pa * 2;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p.s;
  constant r2 : integer := work.t.e;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
