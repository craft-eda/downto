-- Selected use clauses naming constants c of two packages import mutually
-- hiding homographs (LRM 12.4 c).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 117..118 c -> work.p.c@constant
-- CHECK: 127..128 c -> work.q.c@constant
-- CHECK: 161..162 c -> unresolved
-- CHECK: e.vhd:161..162: error[DT0207]: c is ambiguous: use clauses make constant work.p.c and constant work.q.c visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  constant c : bit := '0';
end package;
use work.p.c, work.q.c;
entity e is
  port (x : bit := c);
end entity;
