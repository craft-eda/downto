-- (2 + 3) * 1 ns multiplies an INTEGER sum of converted literals by TIME
-- (LRM 9.3.6). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..50 (2 + 3) * 1 ns : std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- CHECK-NEXT: 36..43 (2 + 3) : std.standard.integer
-- CHECK-NEXT: 37..42 2 + 3 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 37..38 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 41..42 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 46..50 1 ns : std.standard.time
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant c : time := (2 + 3) * 1 ns;
end;
