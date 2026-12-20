architecture a of e is
begin
  process begin
    (hi, lo) <= word;
    (1 => a, 0 => b) <= v after 1 ns;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..114
-- CHECK-NEXT: SimpleSignalAssignment@49..66
-- CHECK-NEXT: Aggregate@49..57
-- CHECK-NEXT: LeftParen@49..50 (
-- CHECK-NEXT: ElementAssociation@50..52
-- CHECK-NEXT: SimpleName@50..52
-- CHECK-NEXT: Identifier@50..52 hi
-- CHECK-NEXT: Comma@52..53 ,
-- CHECK-NEXT: ElementAssociation@54..56
-- CHECK-NEXT: SimpleName@54..56
-- CHECK-NEXT: Identifier@54..56 lo
-- CHECK-NEXT: RightParen@56..57 )
-- CHECK-NEXT: LessEqual@58..60 <=
-- CHECK-NEXT: Waveform@61..65
-- CHECK-NEXT: WaveformElement@61..65
-- CHECK-NEXT: SimpleName@61..65
-- CHECK-NEXT: Identifier@61..65 word
-- CHECK-NEXT: Semicolon@65..66 ;
-- CHECK-NEXT: SimpleSignalAssignment@71..104
-- CHECK-NEXT: Aggregate@71..87
-- CHECK-NEXT: LeftParen@71..72 (
-- CHECK-NEXT: ElementAssociation@72..78
-- CHECK-NEXT: Choices@72..73
-- CHECK-NEXT: Literal@72..73
-- CHECK-NEXT: DecimalLiteral@72..73 1
-- CHECK-NEXT: Arrow@74..76 =>
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 a
-- CHECK-NEXT: Comma@78..79 ,
-- CHECK-NEXT: ElementAssociation@80..86
-- CHECK-NEXT: Choices@80..81
-- CHECK-NEXT: Literal@80..81
-- CHECK-NEXT: DecimalLiteral@80..81 0
-- CHECK-NEXT: Arrow@82..84 =>
-- CHECK-NEXT: SimpleName@85..86
-- CHECK-NEXT: Identifier@85..86 b
-- CHECK-NEXT: RightParen@86..87 )
-- CHECK-NEXT: LessEqual@88..90 <=
-- CHECK-NEXT: Waveform@91..103
-- CHECK-NEXT: WaveformElement@91..103
-- CHECK-NEXT: SimpleName@91..92
-- CHECK-NEXT: Identifier@91..92 v
-- CHECK-NEXT: After@93..98 after
-- CHECK-NEXT: PhysicalLiteral@99..103
-- CHECK-NEXT: DecimalLiteral@99..100 1
-- CHECK-NEXT: SimpleName@101..103
-- CHECK-NEXT: Identifier@101..103 ns
-- CHECK-NEXT: Semicolon@103..104 ;
-- CHECK-NEXT: WaitStatement@109..114
-- CHECK-NEXT: Wait@109..113 wait
-- CHECK-NEXT: Semicolon@113..114 ;
