package p is
  constant a : integer := 2 ** 3 ** 4;
  constant b : integer := 7;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK-NOT: 39..
-- CHECK: 78..79 Literal : integer
-- CHECK-NEXT: input.vhd:46..48: error[DT0106]: exponentiation is not associative; parenthesize
-- CHECK-NOT: error
