-- The body of p0 reads constants of the library package instances p1 and p2,
-- which call its functions. p1.a is read by its own evaluation and p2.a by
-- that of the actual of p2, so those reads have no value and are reported (LRM
-- 14.4.1). p1.b and p2.b are not on a cycle and have theirs, where the actual
-- gives one.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : ?
-- CHECK-NEXT:   constant rb : integer = 5
-- CHECK-NEXT:   constant sa : ?
-- CHECK-NEXT:   constant sb : integer = 7
-- CHECK-NEXT: t.vhd:341..347: warning[DT0917]: a is read by the evaluation of its own declaration, so the read has no value (LRM 14.4.1, 14.4.2.1), in the call of f (in package @work.p1)
-- CHECK-NEXT: t.vhd:498..507: note: reported here
-- CHECK-NEXT: t.vhd:413..422: warning[DT0917]: a of the package instance p2 is read by an evaluation that gives it its value or waits for it, so the read has no value (LRM 14.2, 14.4.1, 14.4.2.1), in the call of h (in package @work.p2)
-- CHECK-NEXT: t.vhd:579..588: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p0 is
  function f return integer;
  function h return integer;
end package;
package g is
  generic (z : integer);
  constant a : integer := 4 + work.p0.f + z;
  constant b : integer := 5 + z;
end package;
package k is
  generic (z : integer);
  constant a : integer := z;
  constant b : integer := 7;
end package;
package p1 is new work.g generic map (z => 0);
package p2 is new work.k generic map (z => work.p0.h);
package body p0 is
  function f return integer is
  begin
    return 1 + work.p1.a;
  end function;
  function h return integer is
  begin
    return 1 + work.p2.a;
  end function;
end package body;
entity top is end entity;
architecture t of top is
  constant ra : integer := work.p1.a;
  constant rb : integer := work.p1.b;
  constant sa : integer := work.p2.a;
  constant sb : integer := work.p2.b;
begin
end architecture;
