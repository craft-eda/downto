-- The base type of a constrained array type is unconstrained (LRM
-- 5.3.2.1), so its 'BASE is no prefix of 'LENGTH (LRM 16.2.3). NVC
-- accepts it; GHDL 6.1.0 stops with an internal error.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 32..38 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 32..33 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 37..38 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 74..87 a'base'length : error
-- CHECK-NEXT: t.vhd:74..87: error[DT0330]: the prefix of 'length must be a constrained array subtype or an array object, not unconstrained array type a
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a is array (0 to 3) of bit;
  constant k : integer := a'base'length;
end package;
