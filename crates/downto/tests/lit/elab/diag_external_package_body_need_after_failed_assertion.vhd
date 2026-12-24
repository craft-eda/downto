-- A function of a library package body adds the deferred constant of
-- package q, then asserts with severity failure a condition that value
-- does not meet (DT0411), before it reads a constant of package t, whose
-- declaration reads a constant of the body of p declared after the call.
-- The assertion ends the call (LRM 10.3), so t is not needed by it: no
-- cycle of packages is met and the constant of t has its value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 9
-- CHECK-NEXT: t.vhd:850..851: error[DT0411]: assertion violation of severity failure: "v is too large", in the call of g (in package @work.p)
-- CHECK-NEXT: t.vhd:716..770: note: evaluation stopped here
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
    v := v + work.q.b;
    assert v < 3 report "v is too large" severity failure;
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
