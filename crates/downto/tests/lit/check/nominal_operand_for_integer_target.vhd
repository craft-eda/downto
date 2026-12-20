package p is
  type W is range 0 to 255;
  constant wa : W := 1;
  constant b : integer := wa + 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: Unresolved : integer
-- CHECK: error[DT0302]: no interpretation matches the required types
