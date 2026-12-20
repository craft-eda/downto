architecture a of e is
begin
  process begin
    q <= a when sel = "00" else b when sel = "01" else c;
    q <= transport a after 1 ns when en else b;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..160
-- CHECK-NEXT: ConditionalSignalAssignment@49..102
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 q
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: ConditionalWaveforms@54..101
-- CHECK-NEXT: ConditionalWaveform@54..71
-- CHECK-NEXT: Waveform@54..55
-- CHECK-NEXT: WaveformElement@54..55
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 a
-- CHECK-NEXT: When@56..60 when
-- CHECK-NEXT: BinaryExpr@61..71
-- CHECK-NEXT: SimpleName@61..64
-- CHECK-NEXT: Identifier@61..64 sel
-- CHECK-NEXT: Equal@65..66 =
-- CHECK-NEXT: Literal@67..71
-- CHECK-NEXT: StringLiteral@67..71 "00"
-- CHECK-NEXT: Else@72..76 else
-- CHECK-NEXT: ConditionalWaveform@77..94
-- CHECK-NEXT: Waveform@77..78
-- CHECK-NEXT: WaveformElement@77..78
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 b
-- CHECK-NEXT: When@79..83 when
-- CHECK-NEXT: BinaryExpr@84..94
-- CHECK-NEXT: SimpleName@84..87
-- CHECK-NEXT: Identifier@84..87 sel
-- CHECK-NEXT: Equal@88..89 =
-- CHECK-NEXT: Literal@90..94
-- CHECK-NEXT: StringLiteral@90..94 "01"
-- CHECK-NEXT: Else@95..99 else
-- CHECK-NEXT: ConditionalWaveform@100..101
-- CHECK-NEXT: Waveform@100..101
-- CHECK-NEXT: WaveformElement@100..101
-- CHECK-NEXT: SimpleName@100..101
-- CHECK-NEXT: Identifier@100..101 c
-- CHECK-NEXT: Semicolon@101..102 ;
-- CHECK-NEXT: ConditionalSignalAssignment@107..150
-- CHECK-NEXT: SimpleName@107..108
-- CHECK-NEXT: Identifier@107..108 q
-- CHECK-NEXT: LessEqual@109..111 <=
-- CHECK-NEXT: DelayMechanism@112..121
-- CHECK-NEXT: Transport@112..121 transport
-- CHECK-NEXT: ConditionalWaveforms@122..149
-- CHECK-NEXT: ConditionalWaveform@122..142
-- CHECK-NEXT: Waveform@122..134
-- CHECK-NEXT: WaveformElement@122..134
-- CHECK-NEXT: SimpleName@122..123
-- CHECK-NEXT: Identifier@122..123 a
-- CHECK-NEXT: After@124..129 after
-- CHECK-NEXT: PhysicalLiteral@130..134
-- CHECK-NEXT: DecimalLiteral@130..131 1
-- CHECK-NEXT: SimpleName@132..134
-- CHECK-NEXT: Identifier@132..134 ns
-- CHECK-NEXT: When@135..139 when
-- CHECK-NEXT: SimpleName@140..142
-- CHECK-NEXT: Identifier@140..142 en
-- CHECK-NEXT: Else@143..147 else
-- CHECK-NEXT: ConditionalWaveform@148..149
-- CHECK-NEXT: Waveform@148..149
-- CHECK-NEXT: WaveformElement@148..149
-- CHECK-NEXT: SimpleName@148..149
-- CHECK-NEXT: Identifier@148..149 b
-- CHECK-NEXT: Semicolon@149..150 ;
-- CHECK-NEXT: WaitStatement@155..160
-- CHECK-NEXT: Wait@155..159 wait
-- CHECK-NEXT: Semicolon@159..160 ;
