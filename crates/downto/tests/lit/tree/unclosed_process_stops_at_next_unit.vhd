architecture rtl of e is
begin
  process begin
    wait;
entity next_one is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..57
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..16
-- CHECK: Of@17..19 of
-- CHECK-NEXT: SimpleName@20..21
-- CHECK: Is@22..24 is
-- CHECK-NEXT: DeclarativePart@25..25
-- CHECK-NEXT: Begin@25..30 begin
-- CHECK-NEXT: OpaqueStatements@33..56
-- CHECK: End@57..57 missing
-- CHECK: EntityDeclaration@57..80
-- CHECK: input.vhd:33..40: error[DT0101]: construct is not closed before the end of the region
-- CHECK-NOT: error[
