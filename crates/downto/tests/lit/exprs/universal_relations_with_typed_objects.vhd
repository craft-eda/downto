-- A typed object on one side fixes the relation's type, and the universal
-- expression on the other side converts its literals to it, also for a
-- user integer type (LRM 9.3.6). Both reference tools accept them.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..44 0 to 100 : universal_integer range
-- CHECK-NEXT: 36..37 0 : universal_integer
-- CHECK-NEXT: 41..44 100 : universal_integer
-- CHECK-NEXT: 72..73 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 100..101 3 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 129..138 n = 1 + 2 : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 129..130 n : std.standard.integer
-- CHECK-NEXT: 133..138 1 + 2 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 133..134 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 137..138 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 166..175 2 * 3 = n : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 166..171 2 * 3 : std.standard.integer via implicit "*" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 166..167 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 170..171 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 174..175 n : std.standard.integer
-- CHECK-NEXT: 203..212 m = 1 + 2 : std.standard.boolean via implicit "=" [work.p.my_int, work.p.my_int] of work.p.my_int
-- CHECK-NEXT: 203..204 m : work.p.my_int
-- CHECK-NEXT: 207..212 1 + 2 : work.p.my_int via implicit "+" [work.p.my_int, work.p.my_int] of work.p.my_int
-- CHECK-NEXT: 207..208 1 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 211..212 2 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 240..253 m * 2 > 1 + 4 : std.standard.boolean via implicit ">" [work.p.my_int, work.p.my_int] of work.p.my_int
-- CHECK-NEXT: 240..245 m * 2 : work.p.my_int via implicit "*" [work.p.my_int, work.p.my_int] of work.p.my_int
-- CHECK-NEXT: 240..241 m : work.p.my_int
-- CHECK-NEXT: 244..245 2 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 248..253 1 + 4 : work.p.my_int via implicit "+" [work.p.my_int, work.p.my_int] of work.p.my_int
-- CHECK-NEXT: 248..249 1 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 252..253 4 : work.p.my_int (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  constant n : integer := 3;
  constant m : my_int := 3;
  constant a : boolean := n = 1 + 2;
  constant b : boolean := 2 * 3 = n;
  constant c : boolean := m = 1 + 2;
  constant d : boolean := m * 2 > 1 + 4;
end;
