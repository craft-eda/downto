package p is
  constant a : integer := ((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((1))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:102..103: error[DT0104]: nesting limit exceeded
-- CHECK-NOT: error
