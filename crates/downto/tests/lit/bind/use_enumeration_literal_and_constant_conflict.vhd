-- An enumeration literal and a constant with the same designator hide each
-- other: not every one of them is overloadable (LRM 12.4 c).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 162..163 z -> unresolved
-- CHECK: e.vhd:162..163: error[DT0207]: z is ambiguous: use clauses make constant work.q.z and literal work.p.z visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  type t is (z, o);
end package;
package q is
  constant z : bit := '0';
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : bit := z);
end entity;
