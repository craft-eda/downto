-- Two library package bodies whose constants call a function of the other
-- package: whichever body comes first calls a subprogram whose body is not
-- elaborated yet, an error (LRM 14.2, 14.4.2.1). One DT0413 at that call;
-- the other body is elaborated after it and has its value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   u: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 4
-- CHECK-NEXT:     constant c : integer = 4
-- CHECK-NEXT:   v: work.reader(a)
-- CHECK-NEXT:     constant r1 : ?
-- CHECK-NEXT:     constant r2 : integer = 6
-- CHECK-NEXT: t.vhd:477..486: error[DT0413]: h is called before its body is elaborated: the body is in the body of package p2, which is elaborated after this one, as the packages depend on each other through their bodies (LRM 14.2, 14.4.2.1) (in package @work.p1)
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
  function f return integer is
  begin
    return base;
  end function;
  constant k : integer := work.p2.h + 1;
end package body;
package body p2 is
  constant base : integer := << constant .top.u.c : integer >> * 10;
  function h return integer is
  begin
    return base;
  end function;
  constant m : integer := work.p1.f + 2;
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
