-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: function work.p.r : [std.standard.bit_vector return std.standard.integer]
-- CHECK-NEXT: parameter work.p.r.v : std.standard.bit_vector
-- CHECK-NEXT: subtype work.p.t : std.standard.bit
-- CHECK-NEXT: t.vhd:73..74: error[DT0310]: r is not a resolution function for bit: it must be a function of one parameter of a one-dimensional unconstrained array of bit, returning bit
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function r(v : bit_vector) return integer;
  subtype t is r bit;
end;
