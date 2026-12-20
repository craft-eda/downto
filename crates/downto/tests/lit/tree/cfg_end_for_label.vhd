configuration c of top is
  for rtl
  end for rtl;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BlockConfiguration@28..50
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: End@38..41 end
-- CHECK-NEXT: For@42..45 for
-- CHECK-NEXT: ClosingName@46..49
-- CHECK-NEXT: Identifier@46..49 rtl
-- CHECK-NEXT: Semicolon@49..50 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:46..49: error[DT0102]: closing label without a statement label
-- CHECK-NOT: error[
