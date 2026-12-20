package p is
  type T is range 0 to 9;
  type V is array (1 to 2) of T;
  function values return V;
  constant data : V := values;
  constant y : T := data(0);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: Index : T@20
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0304]: index outside array range
