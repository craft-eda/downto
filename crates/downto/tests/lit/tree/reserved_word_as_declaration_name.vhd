package p is
  constant signal : bit := '0';
  constant k : bit := '1';
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConstantDeclaration@15..44
-- CHECK-NEXT: Constant@15..23 constant
-- CHECK-NEXT: IdentifierList@24..30
-- CHECK-NEXT: DefiningName@24..30
-- CHECK: Colon@31..32 :
-- CHECK-NEXT: SubtypeIndication@33..36
-- CHECK-NEXT: SimpleName@33..36
-- CHECK: Assign@37..39 :=
-- CHECK-NEXT: Literal@40..43
-- CHECK-NEXT: CharacterLiteral@40..43 '0'
-- CHECK-NEXT: Semicolon@43..44 ;
-- CHECK: ConstantDeclaration@47..71
-- CHECK: input.vhd:24..30: error[DT0101]: a reserved word cannot be an identifier
-- CHECK-NOT: error[
