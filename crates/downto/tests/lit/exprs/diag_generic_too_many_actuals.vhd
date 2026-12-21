-- A positional generic map has at most one actual per formal (LRM
-- 6.5.7.2); gp has five generics. GHDL reports too many actuals; NVC
-- rejects the positional string actuals instead.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 234..235 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 237..238 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 250..251 5 : error
-- CHECK-NEXT: t.vhd:250..251: error[DT0352]: too many actuals: the generic list has 5 generics (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (
    type t;
    K : t;
    LIMIT : natural;
    function combine(a, b : t) return t;
    function "+"(a, b : t) return t is <>
  );
end package;
package u is
  package tm is new work.gp generic map (integer, 0, 2, "-", "+", 5);
end package;
