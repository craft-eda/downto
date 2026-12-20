package p is
  function f(x : integer) return integer;
  constant a : integer := f(1, 2);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0101]: expected ')'
