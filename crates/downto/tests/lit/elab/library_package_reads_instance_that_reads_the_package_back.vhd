-- Packages and library package instances that read each other through bodies
-- without a cycle of declarations: every constant has its value (LRM 14.2,
-- 14.4.2.9), of the instances, of those declared in them and of the package
-- that reads them.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : integer = 10
-- CHECK-NEXT:   constant rb : integer = 7
-- CHECK-NEXT:   constant rc : integer = 100
-- CHECK-NEXT:   constant rd : integer = 18
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p0 is
  function f return integer;
end package;
package g is
  generic (z : integer);
  constant a : integer := work.p0.f + z;
  constant b : integer := 5 + z;
  package n is new work.k generic map (z => z + work.p0.f);
end package;
package k is
  generic (z : integer);
  constant c : integer := 10 * z;
end package;
package p1 is new work.g generic map (z => 2);
package p3 is
  constant c : integer := 8 + work.p1.a;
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
  constant rb : integer := work.p1.b;
  constant rc : integer := work.p1.n.c;
  constant rd : integer := work.p3.c;
begin
end architecture;
