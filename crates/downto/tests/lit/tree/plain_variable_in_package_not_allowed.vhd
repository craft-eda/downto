package p is
  variable v : integer;
  constant k : integer := 1;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: VariableDeclaration@15..36
-- CHECK-NEXT: Variable@15..23 variable
-- CHECK-NEXT: IdentifierList@24..25
-- CHECK: Colon@26..27 :
-- CHECK-NEXT: SubtypeIndication@28..35
-- CHECK: Semicolon@35..36 ;
-- CHECK: ConstantDeclaration@39..65
-- CHECK: input.vhd:15..23: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK-NOT: error[
