package p is
  constant c : t := ;
  constant k : t := 1;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConstantDeclaration@15..34
-- CHECK-NEXT: Constant@15..23 constant
-- CHECK-NEXT: IdentifierList@24..25
-- CHECK: Colon@26..27 :
-- CHECK-NEXT: SubtypeIndication@28..29
-- CHECK: Assign@30..32 :=
-- CHECK-NEXT: Missing@33..33
-- CHECK-NEXT: Semicolon@33..34 ;
-- CHECK: ConstantDeclaration@37..57
-- CHECK: input.vhd:33..33: error[DT0101]: expected an expression
-- CHECK-NOT: error[
