architecture a of e is
begin
  process begin
    with sel select? q <= transport a after 1 ns when "1-", b when others;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..129
-- CHECK-NEXT: SelectedSignalAssignment@49..119
-- CHECK-NEXT: With@49..53 with
-- CHECK-NEXT: SimpleName@54..57
-- CHECK-NEXT: Identifier@54..57 sel
-- CHECK-NEXT: Select@58..64 select
-- CHECK-NEXT: Question@64..65 ?
-- CHECK-NEXT: SimpleName@66..67
-- CHECK-NEXT: Identifier@66..67 q
-- CHECK-NEXT: LessEqual@68..70 <=
-- CHECK-NEXT: DelayMechanism@71..80
-- CHECK-NEXT: Transport@71..80 transport
-- CHECK-NEXT: SelectedWaveforms@81..118
-- CHECK-NEXT: SelectedWaveform@81..103
-- CHECK-NEXT: Waveform@81..93
-- CHECK-NEXT: WaveformElement@81..93
-- CHECK-NEXT: SimpleName@81..82
-- CHECK-NEXT: Identifier@81..82 a
-- CHECK-NEXT: After@83..88 after
-- CHECK-NEXT: PhysicalLiteral@89..93
-- CHECK-NEXT: DecimalLiteral@89..90 1
-- CHECK-NEXT: SimpleName@91..93
-- CHECK-NEXT: Identifier@91..93 ns
-- CHECK-NEXT: When@94..98 when
-- CHECK-NEXT: Choices@99..103
-- CHECK-NEXT: Literal@99..103
-- CHECK-NEXT: StringLiteral@99..103 "1-"
-- CHECK-NEXT: Comma@103..104 ,
-- CHECK-NEXT: SelectedWaveform@105..118
-- CHECK-NEXT: Waveform@105..106
-- CHECK-NEXT: WaveformElement@105..106
-- CHECK-NEXT: SimpleName@105..106
-- CHECK-NEXT: Identifier@105..106 b
-- CHECK-NEXT: When@107..111 when
-- CHECK-NEXT: Choices@112..118
-- CHECK-NEXT: Others@112..118 others
-- CHECK-NEXT: Semicolon@118..119 ;
-- CHECK-NEXT: WaitStatement@124..129
-- CHECK-NEXT: Wait@124..128 wait
-- CHECK-NEXT: Semicolon@128..129 ;
