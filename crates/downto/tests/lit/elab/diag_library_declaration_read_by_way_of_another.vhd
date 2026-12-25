-- The initial value of p1.a calls a function that reads p1.b, whose initial
-- value reads p1.a. No value of p1.a is defined then (LRM 14.4.1), so that
-- read is reported and neither has a value.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : ?
-- CHECK-NEXT:   constant rb : ?
-- CHECK-NEXT: t.vhd:137..138: warning[DT0917]: a is read by the evaluation of its own declaration, so the read has no value (LRM 14.4.1, 14.4.2.1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p0 is
  function f return integer;
end package;
package p1 is
  constant a : integer := 4 + work.p0.f;
  constant b : integer := a + 1;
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
begin end architecture;
