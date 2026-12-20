package p is
  constant a : t := (1 to 3);
  constant b : t := (x, 1 to 3);
  constant c : t := (1 to 3 => x);
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:34..40: error[DT0101]: a range is not an expression
-- CHECK-NEXT: input.vhd:67..73: error[DT0101]: a range is not an expression
-- CHECK-NOT: error[
