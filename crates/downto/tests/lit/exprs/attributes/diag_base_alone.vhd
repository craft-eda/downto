-- 'BASE is only the prefix of another attribute (LRM 16.2.2); both
-- reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 44..50 0 to 9 : std.standard.integer range
-- CHECK-NEXT: 44..45 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 49..50 9 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 78..86 idx'base : error
-- CHECK-NEXT: t.vhd:78..86: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  subtype idx is integer range 0 to 9;
  constant c : integer := idx'base;
end;
