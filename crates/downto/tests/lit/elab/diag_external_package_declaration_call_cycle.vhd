-- A library package declaration calls a function of another package whose
-- body reads a constant of that declaration declared after the call: the
-- body waits for that constant, and the declaration waits for the body of
-- the function, so the parts wait for each other (LRM 14.2, 14.4.2.1). One
-- DT0413 at the call; the body then reads the constant and has its value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 6
-- CHECK-NEXT: t.vhd:317..326: error[DT0413]: f is called before its body is elaborated: the body is in the body of package p2, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.p1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p2 is
  function f return integer;
  constant d : integer;
end package;
package p1 is
  constant c : integer := << constant .top.u.c : integer >>;
  constant k : integer := work.p2.f;
  constant c2 : integer := c + 1;
end package;
package body p2 is
  constant b : integer := work.p1.c2 + 1;
  function f return integer is
  begin
    return b;
  end function;
  constant d : integer := b;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.k;
  constant r2 : integer := work.p2.d;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
