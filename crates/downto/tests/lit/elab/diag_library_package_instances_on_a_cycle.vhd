-- Two library package instances read each other through a function. i1.a and
-- i2.a wait for each other in every order of the instances (LRM 14.2, 14.4.1),
-- so the reads of the two are reported; the other constants have their values,
-- also where they read the other instance.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : ?
-- CHECK-NEXT:   constant rb : integer = 1
-- CHECK-NEXT:   constant sa : ?
-- CHECK-NEXT:   constant sb : integer = 3
-- CHECK-NEXT: t.vhd:330..337: warning[DT0917]: a of the package instance i2 is read by an evaluation that gives it its value or waits for it, so the read has no value (LRM 14.2, 14.4.1, 14.4.2.1), in the call of f (in package @work.i1)
-- CHECK-NEXT: t.vhd:477..486: note: reported here
-- CHECK-NEXT: t.vhd:378..385: warning[DT0917]: a of the package instance i1 is read by an evaluation that gives it its value or waits for it, so the read has no value (LRM 14.2, 14.4.1, 14.4.2.1) (in package @work.i2)
-- CHECK-NEXT: t.vhd:243..252: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p0 is
  function f return integer;
end package;
package g1 is
  generic (z : integer);
  constant c : integer := z;
  constant a : integer := work.p0.f + z;
end package;
package g2 is
  generic (z : integer);
  constant a : integer := work.i1.a + z;
  constant b : integer := work.i1.c + z;
end package;
package i1 is new work.g1 generic map (z => 1);
package i2 is new work.g2 generic map (z => 2);
package body p0 is
  function f return integer is
  begin
    return work.i2.a;
  end function;
end package body;
entity top is end entity;
architecture t of top is
  constant ra : integer := work.i1.a;
  constant rb : integer := work.i1.c;
  constant sa : integer := work.i2.a;
  constant sb : integer := work.i2.b;
begin
end architecture;
