package p is
  constant a : bit := '0'
  constant b : bit := '1';
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConstantDeclaration@15..41
-- CHECK-NEXT: Constant@15..23 constant
-- CHECK-NEXT: IdentifierList@24..25
-- CHECK: Colon@26..27 :
-- CHECK-NEXT: SubtypeIndication@28..31
-- CHECK: Assign@32..34 :=
-- CHECK-NEXT: Literal@35..38
-- CHECK: Semicolon@41..41 missing
-- CHECK: ConstantDeclaration@41..65
-- CHECK: input.vhd:41..41: error[DT0101]: expected ';'
-- CHECK-NOT: error[
