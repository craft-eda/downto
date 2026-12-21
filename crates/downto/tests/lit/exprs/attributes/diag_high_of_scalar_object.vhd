-- 'HIGH of an object needs an array (LRM 16.2.3); a scalar prefix is a
-- type or subtype (LRM 16.2.2). Both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..40 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 68..74 n'high : error
-- CHECK-NEXT: t.vhd:68..74: error[DT0330]: attribute 'high needs an array prefix, not an object of scalar integer type integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant n : natural := 3;
  constant c : integer := n'high;
end;
