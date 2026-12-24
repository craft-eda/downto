-- A function of a library package body divides by the deferred constant
-- of package q, zero once q is elaborated, then reads a constant of
-- package t, whose declaration reads a constant of the body of p declared
-- after the call. The division fails (DT0402) and ends the call, so t is
-- not needed by it: no cycle of packages is met, t is elaborated after the
-- body of p, and its constant has its value (LRM 4.8, 14.2).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 9
-- CHECK-NEXT: t.vhd:793..794: error[DT0402]: division by zero, in the call of g (in package @work.p)
-- CHECK-NEXT: t.vhd:698..712: note: evaluation stopped here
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
    v := 100 / work.q.b;
    v := v + work.t.e;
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
