architecture a of e is
begin
  with s select
    y <= a when "00",
         b when "01" | "10",
         c when others;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..119
-- CHECK-NEXT: ConcurrentSelectedSignalAssignment@31..119
-- CHECK-NEXT: With@31..35 with
-- CHECK-NEXT: SimpleName@36..37
-- CHECK-NEXT: Identifier@36..37 s
-- CHECK-NEXT: Select@38..44 select
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 y
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: SelectedWaveforms@54..118
-- CHECK-NEXT: SelectedWaveform@54..65
-- CHECK-NEXT: Waveform@54..55
-- CHECK-NEXT: WaveformElement@54..55
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 a
-- CHECK-NEXT: When@56..60 when
-- CHECK-NEXT: Choices@61..65
-- CHECK-NEXT: Literal@61..65
-- CHECK-NEXT: StringLiteral@61..65 "00"
-- CHECK-NEXT: Comma@65..66 ,
-- CHECK-NEXT: SelectedWaveform@76..94
-- CHECK-NEXT: Waveform@76..77
-- CHECK-NEXT: WaveformElement@76..77
-- CHECK-NEXT: SimpleName@76..77
-- CHECK-NEXT: Identifier@76..77 b
-- CHECK-NEXT: When@78..82 when
-- CHECK-NEXT: Choices@83..94
-- CHECK-NEXT: Literal@83..87
-- CHECK-NEXT: StringLiteral@83..87 "01"
-- CHECK-NEXT: Bar@88..89 |
-- CHECK-NEXT: Literal@90..94
-- CHECK-NEXT: StringLiteral@90..94 "10"
-- CHECK-NEXT: Comma@94..95 ,
-- CHECK-NEXT: SelectedWaveform@105..118
-- CHECK-NEXT: Waveform@105..106
-- CHECK-NEXT: WaveformElement@105..106
-- CHECK-NEXT: SimpleName@105..106
-- CHECK-NEXT: Identifier@105..106 c
-- CHECK-NEXT: When@107..111 when
-- CHECK-NEXT: Choices@112..118
-- CHECK-NEXT: Others@112..118 others
-- CHECK-NEXT: Semicolon@118..119 ;
