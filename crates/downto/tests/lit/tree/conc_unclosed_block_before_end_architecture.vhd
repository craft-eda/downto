architecture a of e is
begin
  b: block begin
    y <= a;
end architecture a;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ArchitectureBody@0..77
-- CHECK-NEXT: Architecture@0..12 architecture
-- CHECK-NEXT: DefiningName@13..14
-- CHECK-NEXT: Identifier@13..14 a
-- CHECK-NEXT: Of@15..17 of
-- CHECK-NEXT: SimpleName@18..19
-- CHECK-NEXT: Identifier@18..19 e
-- CHECK-NEXT: Is@20..22 is
-- CHECK-NEXT: DeclarativePart@23..23
-- CHECK-NEXT: Begin@23..28 begin
-- CHECK-NEXT: ConcurrentStatements@31..57
-- CHECK-NEXT: BlockStatement@31..57
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 b
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: Block@34..39 block
-- CHECK-NEXT: DeclarativePart@40..40
-- CHECK-NEXT: Begin@40..45 begin
-- CHECK-NEXT: ConcurrentStatements@50..57
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@50..57
-- CHECK-NEXT: SimpleName@50..51
-- CHECK-NEXT: Identifier@50..51 y
-- CHECK-NEXT: LessEqual@52..54 <=
-- CHECK-NEXT: Waveform@55..56
-- CHECK-NEXT: WaveformElement@55..56
-- CHECK-NEXT: SimpleName@55..56
-- CHECK-NEXT: Identifier@55..56 a
-- CHECK-NEXT: Semicolon@56..57 ;
-- CHECK-NEXT: End@57..57 missing
-- CHECK-NEXT: Block@57..57 missing
-- CHECK-NEXT: Semicolon@57..57 missing
-- CHECK-NEXT: End@58..61 end
-- CHECK-NEXT: Architecture@62..74 architecture
-- CHECK-NEXT: ClosingName@75..76
-- CHECK-NEXT: Identifier@75..76 a
-- CHECK-NEXT: Semicolon@76..77 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:57..57: error[DT0101]: expected 'end block'
-- CHECK-NOT: error[
