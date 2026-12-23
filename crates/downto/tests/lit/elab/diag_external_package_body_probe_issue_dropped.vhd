-- A constant of a library package body whose aggregate reads the deferred
-- constant of another package, whose body is elaborated first (LRM 4.8,
-- 14.2), then calls a function with an assertion. The evaluation that
-- finds the need also evaluates the call, and is undone; the evaluation
-- done again stops at the element outside its subtype (DT0400), so the
-- assertion is not reported.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 4
-- CHECK-NEXT: t.vhd:627..635: error[DT0400]: value -6 is outside the range 0 to 2147483647 of natural (in package @work.p)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package q is
  constant b : integer;
end package;
package p is
  constant pa : integer := << constant .top.u.c : integer >>;
  constant x : integer;
end package;
package body q is
  constant b : integer := work.p.pa - 10;
end package body;
package body p is
  type nat_vec is array (positive range <>) of natural;
  function noisy (v : integer) return integer is
  begin
    assert v < 0 report "assert fired" severity error;
    return v;
  end function;
  constant v : nat_vec(1 to 2) := (work.q.b, noisy(pa));
  constant x : integer := pa;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p.x;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
