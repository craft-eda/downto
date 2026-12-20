package p is
  type W is range 0 to 255;
  constant wa : W := 1;
  constant b : integer := wa + 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 62..63 Literal : W@20
-- CHECK-NEXT: 91..97 Unresolved : integer
-- CHECK: input.vhd:91..97: error[DT0302]: no interpretation matches the required types
