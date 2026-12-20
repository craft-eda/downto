-- A resolution function has one parameter, an unconstrained array of the
-- resolved subtype's type (LRM 4.6).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.r : [std.standard.bit, std.standard.bit return std.standard.bit]
-- CHECK-NEXT: parameter work.p.r.a : std.standard.bit
-- CHECK-NEXT: parameter work.p.r.b : std.standard.bit
-- CHECK-NEXT: subtype work.p.t : std.standard.bit
-- CHECK-NEXT: t.vhd:65..66: error[DT0310]: r is not a resolution function for bit: it must be a function of one parameter of a one-dimensional unconstrained array of bit, returning bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function r(a, b : bit) return bit;
  subtype t is r bit;
end;
