package p is
  constant c : t := ((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((1))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));
  constant k : t := 1;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: Error@96..99
-- CHECK: ConstantDeclaration@166..186
-- CHECK: input.vhd:96..97: error[DT0104]: nesting limit exceeded
-- CHECK-NOT: error[
