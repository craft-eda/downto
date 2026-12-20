package p is
  constant a : integer := 1;
  constant A : integer := 2;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 39..40 Literal : integer
-- CHECK-NEXT: 68..69 Literal : integer
-- CHECK: input.vhd:53..54: error[DT0208]: duplicate declaration
