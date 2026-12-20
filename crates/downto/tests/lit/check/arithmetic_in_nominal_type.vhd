package p is
  type W is range 0 to 255;
  constant a : W := 1;
  constant b : W := a + 2;
  constant c : W := a * a;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 61..62 Literal : W@20
-- CHECK-NEXT: 84..89 Arithmetic : W@20
-- CHECK-NEXT: 111..116 Arithmetic : W@20
