package p is
  type T is range 0 to 7;
  constant a : T := f(1);
  function f(x : integer) return T;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 59..63 Unresolved : T@20
-- CHECK: input.vhd:59..60: error[DT0206]: name is not visible here
