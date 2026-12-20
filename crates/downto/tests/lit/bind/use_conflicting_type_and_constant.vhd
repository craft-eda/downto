-- A type and a constant with the same designator imported by two use
-- clauses hide each other (LRM 12.4 c).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 158..159 c -> unresolved
-- CHECK: e.vhd:158..159: error[DT0207]: c is ambiguous: use clauses make constant work.q.c and type work.p.c visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type c is (u, v);
end package;
package q is
  constant c : bit := '0';
end package;
use work.p.all, work.q.all;
entity e is
  port (x : bit := c);
end entity;
