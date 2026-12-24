-- A function of a library package body calls another one, whose
-- statements read the deferred constants of other packages, and has a
-- constant that reads one too. The called function returns without the
-- value it lacks, and its caller goes on with the statements after the
-- call (LRM 4.3: a pure function has no other effect). Each body is
-- elaborated before its constant is read (LRM 4.8, 14.2); the constants
-- have their values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 58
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
  function h (x : integer) return integer is
    variable w : integer := x;
  begin
    w := w + work.q.b;
    w := w + work.q2.b;
    return w;
  end function;
  function g return integer is
    variable v : integer := 0;
    constant k : integer := work.q.b;
  begin
    v := h(1);
    v := v + h(k);
    v := v + work.q2.b;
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
