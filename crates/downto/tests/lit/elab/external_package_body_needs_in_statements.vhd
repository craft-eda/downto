-- A function of a library package body reads the deferred constants of
-- other packages in consecutive sequential statements and in the initial
-- values of its own constants. Each body is elaborated before the call
-- reads its constant (LRM 4.8, 14.2); one evaluation of the declaration
-- that calls the function finds every part it needs, as no statement
-- decides on a value another one lacks. Both constants have their values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 142
-- CHECK-NEXT:     constant r2 : integer = 104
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
  constant e : integer := work.p.pa + 100;
end package;
package body p is
  function g return integer is
    constant k1 : integer := work.q.b;
    constant k2 : integer := work.q2.b;
    variable v : integer := 0;
  begin
    v := v + work.q.b;
    v := v + work.q2.b;
    v := v + work.t.e;
    return v + k1 + k2;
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
