-- Literal operands convert to a user integer type through its own "+"
-- (LRM 9.3.6). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 36..44 0 to 100 : universal_integer range
-- CHECK-NEXT: 36..37 0 : universal_integer
-- CHECK-NEXT: 41..44 100 : universal_integer
-- CHECK-NEXT: 71..76 1 + 2 : work.p.my_int via implicit "+" [work.p.my_int, work.p.my_int] of work.p.my_int
-- CHECK-NEXT: 71..72 1 : work.p.my_int (from universal_integer)
-- CHECK-NEXT: 75..76 2 : work.p.my_int (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type my_int is range 0 to 100;
  constant c : my_int := 1 + 2;
end;
