-- Two library package bodies whose constants call a function of the other
-- package declared after them: the body elaborated first calls into the
-- other, whose elaboration then calls back before the body of the first
-- function is elaborated, so the parts wait for each other (LRM 14.2,
-- 14.4.2.1). One DT0413 at the call of the package the hierarchy uses
-- first; the other body then has its value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 6
-- CHECK-NEXT: t.vhd:405..414: error[DT0413]: h is called before its body is elaborated: the body is in the body of package p2, whose elaboration waits, before it reaches the body, for the part that calls it, so the parts wait for each other (LRM 14.2, 14.4.2.1) (in package @work.p1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
end entity;
architecture a of cell is
  constant c : integer := g;
begin
end architecture;
package p1 is
  function f return integer;
  constant k : integer;
end package;
package p2 is
  function h return integer;
  constant m : integer;
end package;
package body p1 is
  constant base : integer := << constant .top.u.c : integer >>;
  constant k : integer := work.p2.h + 1;
  function f return integer is
  begin
    return base;
  end function;
end package body;
package body p2 is
  constant base : integer := << constant .top.u.c : integer >> * 10;
  constant m : integer := work.p1.f + 2;
  function h return integer is
  begin
    return base;
  end function;
end package body;
entity reader is
end entity;
architecture a of reader is
  constant r1 : integer := work.p1.k;
  constant r2 : integer := work.p2.m;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
begin
  u : entity work.cell generic map (g => 4);
  v : entity work.reader;
end architecture;
