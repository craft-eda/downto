architecture a of e is
begin
  process begin
    with sel select q <= a when "00", b when "01" | "10", c when others;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..127
-- CHECK-NEXT: SelectedSignalAssignment@49..117
-- CHECK-NEXT: With@49..53 with
-- CHECK-NEXT: SimpleName@54..57
-- CHECK-NEXT: Identifier@54..57 sel
-- CHECK-NEXT: Select@58..64 select
-- CHECK-NEXT: SimpleName@65..66
-- CHECK-NEXT: Identifier@65..66 q
-- CHECK-NEXT: LessEqual@67..69 <=
-- CHECK-NEXT: SelectedWaveforms@70..116
-- CHECK-NEXT: SelectedWaveform@70..81
-- CHECK-NEXT: Waveform@70..71
-- CHECK-NEXT: WaveformElement@70..71
-- CHECK-NEXT: SimpleName@70..71
-- CHECK-NEXT: Identifier@70..71 a
-- CHECK-NEXT: When@72..76 when
-- CHECK-NEXT: Choices@77..81
-- CHECK-NEXT: Literal@77..81
-- CHECK-NEXT: StringLiteral@77..81 "00"
-- CHECK-NEXT: Comma@81..82 ,
-- CHECK-NEXT: SelectedWaveform@83..101
-- CHECK-NEXT: Waveform@83..84
-- CHECK-NEXT: WaveformElement@83..84
-- CHECK-NEXT: SimpleName@83..84
-- CHECK-NEXT: Identifier@83..84 b
-- CHECK-NEXT: When@85..89 when
-- CHECK-NEXT: Choices@90..101
-- CHECK-NEXT: Literal@90..94
-- CHECK-NEXT: StringLiteral@90..94 "01"
-- CHECK-NEXT: Bar@95..96 |
-- CHECK-NEXT: Literal@97..101
-- CHECK-NEXT: StringLiteral@97..101 "10"
-- CHECK-NEXT: Comma@101..102 ,
-- CHECK-NEXT: SelectedWaveform@103..116
-- CHECK-NEXT: Waveform@103..104
-- CHECK-NEXT: WaveformElement@103..104
-- CHECK-NEXT: SimpleName@103..104
-- CHECK-NEXT: Identifier@103..104 c
-- CHECK-NEXT: When@105..109 when
-- CHECK-NEXT: Choices@110..116
-- CHECK-NEXT: Others@110..116 others
-- CHECK-NEXT: Semicolon@116..117 ;
-- CHECK-NEXT: WaitStatement@122..127
-- CHECK-NEXT: Wait@122..126 wait
-- CHECK-NEXT: Semicolon@126..127 ;
