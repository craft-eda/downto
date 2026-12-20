-- Integer and real literals convert implicitly to the type the context
-- requires (LRM 9.3.6). The result of a universal operator does not, so
-- the operators are those of the required type; a physical literal fixes
-- the multiplication. Both reference tools accept the design.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..44 2 + 3 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 39..40 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 43..44 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 69..78 2.0 * 1.5 : std.standard.real via implicit "*" [std.standard.real, std.standard.real] of std.standard.real
-- CHECK-NEXT: 69..72 2.0 : std.standard.real (from universal_real)
-- CHECK-NEXT: 75..78 1.5 : std.standard.real (from universal_real)
-- CHECK-NEXT: 103..111 2 * 1 ns : std.standard.time via implicit "*" [std.standard.integer, std.standard.time] of std.standard.time
-- CHECK-NEXT: 103..104 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 107..111 1 ns : std.standard.time
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant a : integer := 2 + 3;
  constant r : real := 2.0 * 1.5;
  constant d : time := 2 * 1 ns;
end;
