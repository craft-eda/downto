-- The design of external_package_bodies_own_call_order with the package
-- names swapped: the order of the bodies follows the calls the
-- elaboration of each body makes (LRM 14.2, 14.4.2.1), not the names
-- or the order of the source, so the values are the same.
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
  function g return integer is begin return work.q.f; end function;
  constant pc : integer := g + c1;
end package body;
package body q is
  function f return integer is begin return 5; end function;
  function h return integer is begin return work.p.g2; end function;
  constant qc : integer := work.p.c1 + 1;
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
