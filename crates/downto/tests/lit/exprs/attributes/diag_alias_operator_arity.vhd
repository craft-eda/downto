-- An operator alias of a binary operator denotes a function of two
-- parameters (LRM 6.6.1, 4.5.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: t.vhd:93..96: error[DT0333]: alias "=" denotes a function of 1 parameter, but operator "=" takes two parameters
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  function flip (a : color) return color;
  alias "=" is flip [color return color];
end;
