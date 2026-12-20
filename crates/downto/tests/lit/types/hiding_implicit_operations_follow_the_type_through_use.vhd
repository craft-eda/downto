-- A use clause naming only a type makes its implicit operations visible as
-- well (LRM 12.4).
-- RUN: downto types --unit work.q --overloads + t.vhd | FileCheck %s
-- CHECK: work.q package t.vhd
-- CHECK-NEXT: constant work.q.a : work.p.t
-- CHECK-NEXT: constant work.q.b : work.p.t
-- CHECK-NEXT: overloads "+"
-- CHECK-NEXT: visible implicit "+" of std.standard.integer [std.standard.integer return std.standard.integer]
-- CHECK-NEXT: visible implicit "+" of std.standard.integer [std.standard.integer, std.standard.integer return std.standard.integer]
-- CHECK-NEXT: visible implicit "+" of std.standard.real [std.standard.real return std.standard.real]
-- CHECK-NEXT: visible implicit "+" of std.standard.real [std.standard.real, std.standard.real return std.standard.real]
-- CHECK-NEXT: visible implicit "+" of std.standard.time [std.standard.time return std.standard.time]
-- CHECK-NEXT: visible implicit "+" of std.standard.time [std.standard.time, std.standard.time return std.standard.time]
-- CHECK-NEXT: visible implicit "+" of work.p.t [work.p.t return work.p.t]
-- CHECK-NEXT: visible implicit "+" of work.p.t [work.p.t, work.p.t return work.p.t]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type t is range 0 to 9;
end;
use work.p.t;
package q is
  constant a : t := 1;
  constant b : t := a + a;
end;
