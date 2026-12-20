package p is
  type T is range 0 to 7;
  function f return T;
  function f return integer;
  constant a : T := f;
  constant b : integer := f;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 111..112 Call : T@20
-- CHECK-NEXT: 140..141 Call : integer
