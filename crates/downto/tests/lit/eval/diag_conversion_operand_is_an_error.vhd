-- The value of a constant is an error, and not one left for later, where a
-- literal in parentheses is the operand of its type conversion (LRM 9.3.6).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.c : error
-- CHECK-NEXT: constant work.p.d = "abc" (1 to 3)
-- CHECK-NEXT: t.vhd:46..51: error[DT0323]: a string literal cannot be the operand of a type conversion, here to string, as it has no type of its own (LRM 9.3.6); a qualified expression gives it one
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  constant c : string := string(("abc"));
  constant d : string := string'("abc");
end;
