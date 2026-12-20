package p is
  constant c : integer := 1
  constant d : integer := 2;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConstantDeclaration@15..40
-- CHECK: Semicolon@40..40 missing
-- CHECK: ConstantDeclaration@43..69
-- CHECK: input.vhd:40..40: error[DT0101]: expected ';'
-- CHECK-NOT: error[
