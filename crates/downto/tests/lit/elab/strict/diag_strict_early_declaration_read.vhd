-- Under --strict a read of a declaration before its elaboration gives it a
-- value is the error DT0917: each object that a primary denotes must have a
-- defined value when it is read during elaboration (LRM 14.4.1).
-- RUN: not downto elab --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : ?
-- CHECK-NEXT:   constant rb : ?
-- CHECK-NEXT: t.vhd:137..138: error[DT0917]: a is read by the evaluation of its own declaration, so the read has no value (LRM 14.4.1, 14.4.2.1)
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
