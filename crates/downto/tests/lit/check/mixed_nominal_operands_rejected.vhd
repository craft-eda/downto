package p is
  type W is range 0 to 255;
  type X is range 0 to 255;
  constant wa : W := 1;
  constant xa : X := 1;
  constant b : W := wa + xa;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:137..144: error[DT0302]: no interpretation matches the operand types
-- CHECK-NEXT: input.vhd:20..21: note: expected type declared here
