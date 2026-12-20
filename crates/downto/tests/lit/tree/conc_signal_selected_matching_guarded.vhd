architecture a of e is
begin
  dec: with code select?
    y <= guarded transport "01" after 1 ns when "1-",
                           unaffected when others;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..158
-- CHECK-NEXT: ConcurrentSelectedSignalAssignment@31..158
-- CHECK-NEXT: Label@31..35
-- CHECK-NEXT: DefiningName@31..34
-- CHECK-NEXT: Identifier@31..34 dec
-- CHECK-NEXT: Colon@34..35 :
-- CHECK-NEXT: With@36..40 with
-- CHECK-NEXT: SimpleName@41..45
-- CHECK-NEXT: Identifier@41..45 code
-- CHECK-NEXT: Select@46..52 select
-- CHECK-NEXT: Question@52..53 ?
-- CHECK-NEXT: SimpleName@58..59
-- CHECK-NEXT: Identifier@58..59 y
-- CHECK-NEXT: LessEqual@60..62 <=
-- CHECK-NEXT: Guarded@63..70 guarded
-- CHECK-NEXT: DelayMechanism@71..80
-- CHECK-NEXT: Transport@71..80 transport
-- CHECK-NEXT: SelectedWaveforms@81..157
-- CHECK-NEXT: SelectedWaveform@81..106
-- CHECK-NEXT: Waveform@81..96
-- CHECK-NEXT: WaveformElement@81..96
-- CHECK-NEXT: Literal@81..85
-- CHECK-NEXT: StringLiteral@81..85 "01"
-- CHECK-NEXT: After@86..91 after
-- CHECK-NEXT: PhysicalLiteral@92..96
-- CHECK-NEXT: DecimalLiteral@92..93 1
-- CHECK-NEXT: SimpleName@94..96
-- CHECK-NEXT: Identifier@94..96 ns
-- CHECK-NEXT: When@97..101 when
-- CHECK-NEXT: Choices@102..106
-- CHECK-NEXT: Literal@102..106
-- CHECK-NEXT: StringLiteral@102..106 "1-"
-- CHECK-NEXT: Comma@106..107 ,
-- CHECK-NEXT: SelectedWaveform@135..157
-- CHECK-NEXT: Waveform@135..145
-- CHECK-NEXT: Unaffected@135..145 unaffected
-- CHECK-NEXT: When@146..150 when
-- CHECK-NEXT: Choices@151..157
-- CHECK-NEXT: Others@151..157 others
-- CHECK-NEXT: Semicolon@157..158 ;
