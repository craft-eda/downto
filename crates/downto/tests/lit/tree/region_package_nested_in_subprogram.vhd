package body pb is
  function f return integer is
    package q is
      variable v : integer := 0;
      shared variable w : integer := 0;
    end package q;
  begin
    return 0;
  end;
end package body;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: VariableDeclaration@73..99
-- CHECK: VariableDeclaration@106..139
-- CHECK: input.vhd:106..112: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK-NOT: error[
