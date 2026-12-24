-- Package q reads a function of the body of package p, which reads the
-- external constant of package s, whose declaration reads q: the units
-- depend on each other through the body of p, and no part waits for
-- another on a cycle. The deferred constant e of s has the value of its
-- full declaration in the body of s, 9, a static value (LRM 4.8, 14.2),
-- and d has the value the call gives through q, 12.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 9
-- CHECK-NEXT:     constant r2 : integer = 12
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
  function f return integer;
end package;
package q is
  constant b : integer := 7 + work.p.f;
end package;
package s is
  constant ext : integer := << constant .top.u.c : integer >>;
  constant d : integer := work.q.b;
  constant e : integer;
end package;
package body p is
  constant one : integer := 1;
  function f return integer is
  begin
    return work.s.ext + one;
  end function;
end package body;
package body s is
  constant e : integer := 9;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.s.e;
  constant r2 : integer := work.s.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
