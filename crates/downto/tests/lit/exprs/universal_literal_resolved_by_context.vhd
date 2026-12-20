-- An integer or real literal is universal and converts implicitly to the
-- type its context requires (LRM 9.3.6): a universal operator applies
-- first and its result converts; a physical literal fixes the
-- multiplication.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 39..44 2 + 3 : std.standard.integer (from universal_integer) via implicit "+" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 39..40 2 : universal_integer
-- CHECK-NEXT: 43..44 3 : universal_integer
-- CHECK-NEXT: 69..78 2.0 * 1.5 : std.standard.real (from universal_real) via implicit "*" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 69..72 2.0 : universal_real
-- CHECK-NEXT: 75..78 1.5 : universal_real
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
