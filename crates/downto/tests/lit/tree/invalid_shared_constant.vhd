package p is
  shared constant k : integer := 1;
  constant j : integer := 2;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConstantDeclaration@51..77
-- CHECK: input.vhd:22..30: error[DT0101]: only variables can be shared
-- CHECK-NOT: error[
