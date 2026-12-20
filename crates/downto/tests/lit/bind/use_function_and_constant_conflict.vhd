-- A subprogram and a constant with the same designator imported by two
-- use clauses hide each other: rule c requires every one of them to be a
-- subprogram or enumeration literal (LRM 12.4 c).
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 167..168 f -> unresolved
-- CHECK: e.vhd:167..168: error[DT0207]: f is ambiguous: use clauses make constant work.q.f and function work.p.f visible, which hide each other
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  function f return bit;
end package;
package q is
  constant f : bit := '0';
end package;
use work.p.all;
use work.q.all;
entity e is
  port (x : bit := f);
end entity;
