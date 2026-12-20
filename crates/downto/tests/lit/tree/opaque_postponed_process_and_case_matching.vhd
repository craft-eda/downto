architecture rtl of e is
begin
  p : postponed process begin
    case? s is when "1-" => null; when others => null; end case?;
  end postponed process p;
  u : component c port map (a => b);
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@0..195
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..16
-- CHECK: Of@17..19 of
-- CHECK-NEXT: SimpleName@20..21
-- CHECK: Is@22..24 is
-- CHECK-NEXT: DeclarativePart@25..25
-- CHECK-NEXT: Begin@25..30 begin
-- CHECK-NEXT: OpaqueStatements@33..190
-- CHECK: End@191..194 end
-- CHECK-NEXT: Semicolon@194..195 ;
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
