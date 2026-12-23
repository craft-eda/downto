-- Two library package bodies that call each other's functions: the body of
-- p calls its own pg, which calls q.f, so the body of q is elaborated then
-- (LRM 14.2, 14.4.2.1). The function qh of q calls p.g2 only under a
-- condition elaboration does not take, so the body of q needs nothing of
-- the body of p, and both constants have their values.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : integer = 9
-- CHECK-NEXT:     constant r2 : integer = 5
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
  constant c1 : integer := << constant .top.u.c : integer >>;
  function g2 return integer;
  constant pc : integer;
end package;
package q is
  function f return integer;
  constant qc : integer;
end package;
package body p is
  function g2 return integer is begin return 1; end function;
  function pg return integer is begin return work.q.f + c1; end function;
  constant pc : integer := pg;
end package body;
package body q is
  function f return integer is begin return 5; end function;
  function qh return integer is
  begin
    if work.p.c1 > 100 then
      return work.p.g2;
    end if;
    return work.p.c1 + 1;
  end function;
  constant qc : integer := qh;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p.pc;
  constant r2 : integer := work.q.qc;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
