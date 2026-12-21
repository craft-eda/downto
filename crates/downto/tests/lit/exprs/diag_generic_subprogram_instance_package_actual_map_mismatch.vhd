-- The generic map of interface package p of a generic subprogram is
-- read with the subprogram's generics and, for gproc named through hi,
-- with v replaced by INTEGER (LRM 4.4, 6.5.7.2 a): gr has t => real, so
-- s_bad and m_bad are errors and s_ok is not. NVC 1.23.1 accepts all
-- three; GHDL 6.1.0 stops with an internal error.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 663..670 work.gr : error
-- CHECK-NEXT: 742..749 integer : deferred (association)
-- CHECK-NEXT: 825..832 work.gr : error
-- CHECK-NEXT: t.vhd:663..670: error[DT0350]: the actual of generic t in gr does not match the generic map of generic p (LRM 6.5.7.2)
-- CHECK-NEXT: t.vhd:825..832: error[DT0350]: the actual of generic t in gr does not match the generic map of generic p (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (type t);
end package;
package gi is new work.gp generic map (t => integer);
package gr is new work.gp generic map (t => real);
package holder is
  generic (type v);
  procedure gproc generic (package p is new work.gp generic map (t => v)) parameter (x : integer);
end package;
package body holder is
  procedure gproc generic (package p is new work.gp generic map (t => v)) parameter (x : integer) is
  begin
  end procedure;
end package body;
package hi is new work.holder generic map (v => integer);
package u is
  procedure s_ok is new work.hi.gproc generic map (p => work.gi);
  procedure s_bad is new work.hi.gproc generic map (p => work.gr);
  procedure m_ok generic (package p is new work.gp generic map (t => integer)) parameter (x : integer);
  procedure m_bad is new m_ok generic map (p => work.gr);
end package;
