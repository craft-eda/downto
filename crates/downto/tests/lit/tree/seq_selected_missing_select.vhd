architecture a of e is
begin
  process begin
    with s q <= a when others;
    wait;
  end process;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SequentialStatements@49..85
-- CHECK-NEXT: SelectedSignalAssignment@49..75
-- CHECK-NEXT: With@49..53 with
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 s
-- CHECK-NEXT: Select@55..55 missing
-- CHECK-NEXT: SimpleName@56..57
-- CHECK-NEXT: Identifier@56..57 q
-- CHECK-NEXT: LessEqual@58..60 <=
-- CHECK-NEXT: SelectedWaveforms@61..74
-- CHECK-NEXT: SelectedWaveform@61..74
-- CHECK-NEXT: Waveform@61..62
-- CHECK-NEXT: WaveformElement@61..62
-- CHECK-NEXT: SimpleName@61..62
-- CHECK-NEXT: Identifier@61..62 a
-- CHECK-NEXT: When@63..67 when
-- CHECK-NEXT: Choices@68..74
-- CHECK-NEXT: Others@68..74 others
-- CHECK-NEXT: Semicolon@74..75 ;
-- CHECK-NEXT: WaitStatement@80..85
-- CHECK-NEXT: Wait@80..84 wait
-- CHECK-NEXT: Semicolon@84..85 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:55..55: error[DT0101]: expected 'select'
-- CHECK-NOT: error[
