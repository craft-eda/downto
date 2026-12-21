-- A unary operator alias denotes a function of one parameter (LRM 6.6.1,
-- 4.5.2). GHDL rejects it; NVC accepts it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: t.vhd:96..101: error[DT0333]: alias "not" denotes a function of 2 parameters, but operator "not" takes one parameter
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  function both (a, b : color) return color;
  alias "not" is both [color, color return color];
end;
