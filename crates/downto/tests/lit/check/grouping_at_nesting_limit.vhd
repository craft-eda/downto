package p is
  constant a : integer := (((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((1)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 39..166 Literal : integer
