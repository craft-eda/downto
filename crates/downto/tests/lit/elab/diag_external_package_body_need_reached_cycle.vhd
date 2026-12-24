-- A function of a library package body divides by the deferred constant
-- of package q, one once q is elaborated, then reads a constant of
-- package t, whose declaration reads a constant of the body of p declared
-- after the call. The call reaches the read of t, which waits for the
-- body of p, which waits for t: the packages wait for each other, the
-- read of the deferred constant in t is reported (DT0468, LRM 4.8, 14.2),
-- and neither constant has a value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : ?
-- CHECK-NEXT: t.vhd:571..582: warning[DT0468]: the deferred constant late is read before its full declaration, in the body of package p, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.t)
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
  constant b : integer := work.p.pa - 3;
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
