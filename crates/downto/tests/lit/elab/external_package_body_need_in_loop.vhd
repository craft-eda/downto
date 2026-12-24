-- A function of a library package body has a loop whose range reads the
-- deferred constant of package q, null once q is elaborated, around a read
-- of package t, whose declaration reads a constant of the body of p
-- declared after the call; then a loop with a static range around a read
-- of package q2. The loop on the value lacking decides whether t is read:
-- t is not needed, so no cycle of packages is met and both constants have
-- their values (LRM 4.8, 14.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 42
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
  constant b : integer := work.p.pa - 4;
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
    for i in 1 to work.q.b loop
      v := v + work.t.e;
    end loop;
    for i in 1 to 3 loop
      v := v + work.q2.b;
    end loop;
    return v + work.q.b;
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
