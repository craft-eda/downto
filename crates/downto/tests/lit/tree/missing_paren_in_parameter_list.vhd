package p is
  function f(x : integer return integer;
  constant d : integer := 1;
end package;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SubprogramDeclaration@15..53
-- CHECK: ConstantDeclaration@56..82
-- CHECK: input.vhd:37..37: error[DT0101]: expected ')'
-- CHECK-NOT: error[
