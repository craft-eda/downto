-- An operator alias denotes a function of the operator's arity (LRM
-- 6.6.1, 4.5.2): "not" and "abs" are unary, "**" binary, "-", "+" and
-- "and" both. Both reference tools accept this.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  function both (a, b : color) return color;
  function flip (a : color) return color;
  alias "and" is both [color, color return color];
  alias "**" is both [color, color return color];
  alias "not" is flip [color return color];
  alias "abs" is flip [color return color];
  alias "-" is flip [color return color];
  alias "+" is both [color, color return color];
end;
