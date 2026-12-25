-- Under --strict functions that read declarations elaborated before their
-- calls are not reported, even where the packages lead to each other through
-- their bodies (LRM 14.2, 14.4.1).
-- RUN: downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : integer = 8
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p0 is
  function f return integer;
end package;
package p1 is
  constant b : integer := 3;
  constant a : integer := 4 + work.p0.f;
end package;
package body p0 is
  function f return integer is
  begin
    return 1 + work.p1.b;
  end function;
end package body;
entity top is end entity;
architecture t of top is
  constant ra : integer := work.p1.a;
begin
end architecture;
