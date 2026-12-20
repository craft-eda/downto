-- The parameter of a resolution function must be unconstrained.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.bv4 : std.standard.bit_vector(0 to 3)
-- CHECK-NEXT: function work.p.r : [std.standard.bit_vector return std.standard.bit]
-- CHECK-NEXT: parameter work.p.r.v : work.p.bv4 (base std.standard.bit_vector)
-- CHECK-NEXT: subtype work.p.t : std.standard.bit
-- CHECK-NEXT: t.vhd:99..100: error[DT0310]: r is not a resolution function for bit: it must be a function of one parameter of a one-dimensional unconstrained array of bit, returning bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype bv4 is bit_vector(0 to 3);
  function r(v : bv4) return bit;
  subtype t is r bit;
end;
