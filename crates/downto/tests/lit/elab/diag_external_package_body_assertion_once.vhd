-- An assertion in a function of a library package body that the body calls
-- fires once: static evaluation reports it, and the elaboration of the body
-- with the value of the external name does not report it again.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 6
-- CHECK-NEXT: t.vhd:434..442: warning[DT0412]: assertion violation of severity error: "assert fired", in the call of noisy
-- CHECK-NEXT: t.vhd:327..377: note: reported here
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
  constant x : integer;
end package;
package body p is
  function noisy (v : integer) return integer is
  begin
    assert v < 0 report "assert fired" severity error;
    return v;
  end function;
  constant x : integer := noisy(2) + pa;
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
