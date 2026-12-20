architecture rtl of e is
begin
  g1 : if a1: w > 8 generate
    signal z : bit;
  begin
  end a1;
  elsif a2: w > 4 generate
  else generate
  end;
  end generate g1;
  g2 : case w generate
    when 8 => assert true;
    when others => end;
  end generate;
end rtl;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ArchitectureBody@0..265
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..16
-- CHECK: Of@17..19 of
-- CHECK-NEXT: SimpleName@20..21
-- CHECK: Is@22..24 is
-- CHECK-NEXT: DeclarativePart@25..25
-- CHECK-NEXT: Begin@25..30 begin
-- CHECK-NEXT: OpaqueStatements@33..256
-- CHECK: End@257..260 end
-- CHECK-NEXT: ClosingName@261..264
-- CHECK: Semicolon@264..265 ;
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
