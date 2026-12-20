-- The quotient of two values of a physical type is universal and converts
-- implicitly, also to a user integer type and as an operand (LRM 9.3.6).
-- Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..44 0 to 100 : universal_integer range
-- CHECK-NEXT: 36..37 0 : universal_integer
-- CHECK-NEXT: 41..44 100 : universal_integer
-- CHECK-NEXT: 72..84 10 ns / 1 ps : std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 72..77 10 ns : std.standard.time
-- CHECK-NEXT: 80..84 1 ps : std.standard.time
-- CHECK-NEXT: 111..123 10 ns / 1 ps : work.p.my_int (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 111..116 10 ns : std.standard.time
-- CHECK-NEXT: 119..123 1 ps : std.standard.time
-- CHECK-NEXT: 151..167 10 ns / 1 ps + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 151..163 10 ns / 1 ps : std.standard.integer (from universal_integer) via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 151..156 10 ns : std.standard.time
-- CHECK-NEXT: 159..163 1 ps : std.standard.time
-- CHECK-NEXT: 166..167 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  constant a : integer := 10 ns / 1 ps;
  constant b : my_int := 10 ns / 1 ps;
  constant c : integer := 10 ns / 1 ps + 1;
end;
