-- Two potentially visible homographs that are not both enumeration
-- literals or subprograms are not made directly visible (LRM 12.4 c).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 169..170 c -> unresolved
-- CHECK: e.vhd:169..170: error[DT0207]: c is ambiguous: use clauses make constant work.p.c and constant work.q.c visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
package q is
  constant c : bit := '0';
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : bit := c);
end entity;
