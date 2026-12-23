-- Two library package bodies that depend on each other, each with a
-- function of its own that calls into the other package: the body of q
-- calls its own g while it is elaborated, and g calls p.f, so the body
-- of p is elaborated then, before the call (LRM 14.2, 14.4.2.1). The
-- function h of p is never called during elaboration, so p waits only for
-- the declaration of q, and each body has its value.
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
package q is
  constant c1 : integer := << constant .top.u.c : integer >>;
  function g2 return integer;
  constant pc : integer;
end package;
package p is
  function f return integer;
  constant qc : integer;
end package;
package body q is
  function g2 return integer is begin return 1; end function;
  function g return integer is begin return work.p.f; end function;
  constant pc : integer := g + c1;
end package body;
package body p is
  function f return integer is begin return 5; end function;
  function h return integer is begin return work.q.g2; end function;
  constant qc : integer := work.q.c1 + 1;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.q.pc;
  constant r2 : integer := work.p.qc;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
