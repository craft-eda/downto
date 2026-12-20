package body p is
  property prop is always a;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: PslDeclaration@20..46
-- CHECK: input.vhd:20..28: error[DT0108]: PSL declarations are not supported yet
-- CHECK-NOT: error[
