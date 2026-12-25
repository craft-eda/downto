-- p1.a reads the library package instance i, whose constant reads p1.a: the
-- instance is elaborated for p1.a (LRM 14.2), before p1.a has a value (LRM
-- 14.4.1). The full declaration of the deferred constant p2.d reads j, which
-- reads p2.d (LRM 4.8).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant ra : ?
-- CHECK-NEXT:   constant rc : ?
-- CHECK-NEXT:   constant rd : integer = 1
-- CHECK-NEXT:   constant sd : ?
-- CHECK-NEXT:   constant sc : ?
-- CHECK-NEXT: t.vhd:258..264: warning[DT0917]: a is read before its declaration, in package p1, is elaborated: the elaboration of that package waits, before it reaches the declaration, for the part that reads it, so the parts wait for each other and the read has no value (LRM 14.2, 14.4.1, 14.4.2.1) (in package @work.p1)
-- CHECK-NEXT: t.vhd:184..193: note: reported here
-- CHECK-NEXT: t.vhd:560..566: warning[DT0470]: the deferred constant d is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in package @work.j)
-- CHECK-NEXT: t.vhd:515..524: note: reported here
-- CHECK-NEXT: t.vhd:560..566: warning[DT0470]: the deferred constant d is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in package @work.p2)
-- CHECK-NEXT: t.vhd:515..524: note: reported here
-- CHECK-NEXT: t.vhd:852..861: warning[DT0470]: the deferred constant d is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p0 is
  function f return integer;
end package;
package p1 is
  constant a : integer := work.p0.f;
end package;
package g is
  generic (z : integer);
  constant c : integer := work.p1.a + z;
  constant d : integer := z;
end package;
package i is new work.g generic map (z => 1);
package body p0 is
  function f return integer is
  begin
    return work.i.c;
  end function;
end package body;
package p2 is
  constant d : integer;
end package;
package k is
  generic (z : integer);
  constant c : integer := work.p2.d + z;
end package;
package j is new work.k generic map (z => 1);
package body p2 is
  constant d : integer := work.j.c;
end package body;
entity top is end entity;
architecture t of top is
  constant ra : integer := work.p1.a;
  constant rc : integer := work.i.c;
  constant rd : integer := work.i.d;
  constant sd : integer := work.p2.d;
  constant sc : integer := work.j.c;
begin
end architecture;
