package p is
  type T is range 0 to 9;
  type V is array (1 to 2) of T;
  function values return V;
  constant data : V := values;
  constant x : T := data(2);
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: Call : V@
-- CHECK-NEXT: Index : T@20
