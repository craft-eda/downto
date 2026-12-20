-- A use clause naming only a type makes its implicit operations visible as
-- well (LRM 12.4).
-- RUN: downto types --unit work.q --overloads + t.vhd | FileCheck %s
-- CHECK: constant work.q.a : work.p.t
-- CHECK: constant work.q.b : work.p.t
-- CHECK: visible implicit "+" of work.p.t [work.p.t return work.p.t]
-- CHECK: visible implicit "+" of work.p.t [work.p.t, work.p.t return work.p.t]
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
end;
use work.p.t;
package q is
  constant a : t := 1;
  constant b : t := a + a;
end;
