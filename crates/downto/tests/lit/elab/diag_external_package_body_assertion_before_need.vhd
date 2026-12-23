-- An assertion whose condition reads an external name fires in a constant
-- of a library package body before the constant reads the deferred
-- constant of another package, whose body is then elaborated first (LRM
-- 4.8, 14.2): the evaluation of the constant is undone and done again, and
-- the assertion is reported once.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 44
-- CHECK-NEXT: t.vhd:562..571: warning[DT0412]: assertion violation of severity error: "assert fired", in the call of noisy (in package @work.p)
-- CHECK-NEXT: t.vhd:455..505: note: reported here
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
  constant d : integer;
end package;
package p is
  constant pa : integer := << constant .top.u.c : integer >>;
  constant x : integer;
end package;
package body q is
  constant d : integer := work.p.pa * 10;
end package body;
package body p is
  function noisy (v : integer) return integer is
  begin
    assert v < 0 report "assert fired" severity error;
    return v;
  end function;
  constant x : integer := noisy(pa) + work.q.d;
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
