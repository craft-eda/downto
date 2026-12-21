-- 'LENGTH needs an array prefix (LRM 16.2.3); both reference tools reject
-- a scalar object.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..40 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 68..76 n'length : error
-- CHECK-NEXT: t.vhd:68..76: error[DT0330]: attribute 'length needs an array prefix, not an object of scalar integer type integer
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant n : natural := 3;
  constant c : integer := n'length;
end;
