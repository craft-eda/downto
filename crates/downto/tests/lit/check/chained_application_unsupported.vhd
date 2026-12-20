package p is
  type T is range 0 to 7;
  type V is array (0 to 3) of T;
  function f(x : integer) return V;
  constant a : T := f(1)(2);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:128..135: error[DT0307]: 1 construct in this design unit is outside the checked subset
-- CHECK-NOT: error
