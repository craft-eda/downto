package p is
  function f(x : integer) return integer;
  constant a : integer := f(1, 2);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:81..88: error[DT0307]: 1 construct in this design unit is outside the checked subset
-- CHECK-NOT: error
