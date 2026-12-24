-- q.y and the body of p need each other through the instances i1 and i2 (LRM
-- 4.8, 14.2). The read of p.z is given up for q, which then reads i1 again: the
-- read is reported as DT0468 there, and the values that need it stay unknown.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant b : ?
-- CHECK-NEXT:   constant c : ?
-- CHECK-NEXT: t.vhd:278..286: warning[DT0468]: the deferred constant z is read before its full declaration, in the body of package p, is elaborated: the elaboration of that body waits, before it reaches the full declaration, for the part that reads it, so the parts wait for each other, the result is not defined and the read has no value (LRM 4.8, 14.2) (in package @work.q)
-- CHECK-NEXT: t.vhd:278..286: warning[DT0470]: the deferred constant z is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in package @work.i1)
-- CHECK-NEXT: t.vhd:278..286: warning[DT0470]: the deferred constant z is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in package @work.p)
-- CHECK-NEXT: t.vhd:572..580: warning[DT0470]: the deferred constant z is read, but elaboration gives its full declaration no value, so what depends on it is not known (LRM 4.8) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant j : natural := w;
end package;
package body g is
  constant k : natural := w + work.p.y;
end package body;
package p is
  constant y : natural := 3;
  constant z : natural;
end package;
package i1 is new work.g generic map (w => work.p.z);
package i2 is new work.g generic map (w => work.i1.j);
package q is
  constant y : natural := 6 + work.i1.j;
end package;
package body p is
  constant z : natural := work.i2.j + work.q.y;
end package body;
entity top is
end entity;
architecture t of top is
  constant b : natural := work.p.z;
  constant c : natural := work.q.y;
begin
end architecture;
