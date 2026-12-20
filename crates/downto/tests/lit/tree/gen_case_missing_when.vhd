architecture a of e is
begin
  g: case k generate
  end generate;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: CaseGenerate@31..65
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: Case@34..38 case
-- CHECK-NEXT: SimpleName@39..40
-- CHECK-NEXT: Identifier@39..40 k
-- CHECK-NEXT: Generate@41..49 generate
-- CHECK-NEXT: End@52..55 end
-- CHECK-NEXT: Generate@56..64 generate
-- CHECK-NEXT: Semicolon@64..65 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:49..49: error[DT0101]: expected 'when'
-- CHECK-NOT: error[
