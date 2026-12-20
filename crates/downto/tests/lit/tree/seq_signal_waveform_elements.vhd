architecture a of e is
begin
  process begin
    s <= '1';
    s <= '1', '0' after 5 ns, '1' after 10 ns;
    b <= null after 2 ns;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..141
-- CHECK-NEXT: SimpleSignalAssignment@49..58
-- CHECK-NEXT: SimpleName@49..50
-- CHECK-NEXT: Identifier@49..50 s
-- CHECK-NEXT: LessEqual@51..53 <=
-- CHECK-NEXT: Waveform@54..57
-- CHECK-NEXT: WaveformElement@54..57
-- CHECK-NEXT: Literal@54..57
-- CHECK-NEXT: CharacterLiteral@54..57 '1'
-- CHECK-NEXT: Semicolon@57..58 ;
-- CHECK-NEXT: SimpleSignalAssignment@63..105
-- CHECK-NEXT: SimpleName@63..64
-- CHECK-NEXT: Identifier@63..64 s
-- CHECK-NEXT: LessEqual@65..67 <=
-- CHECK-NEXT: Waveform@68..104
-- CHECK-NEXT: WaveformElement@68..71
-- CHECK-NEXT: Literal@68..71
-- CHECK-NEXT: CharacterLiteral@68..71 '1'
-- CHECK-NEXT: Comma@71..72 ,
-- CHECK-NEXT: WaveformElement@73..87
-- CHECK-NEXT: Literal@73..76
-- CHECK-NEXT: CharacterLiteral@73..76 '0'
-- CHECK-NEXT: After@77..82 after
-- CHECK-NEXT: PhysicalLiteral@83..87
-- CHECK-NEXT: DecimalLiteral@83..84 5
-- CHECK-NEXT: SimpleName@85..87
-- CHECK-NEXT: Identifier@85..87 ns
-- CHECK-NEXT: Comma@87..88 ,
-- CHECK-NEXT: WaveformElement@89..104
-- CHECK-NEXT: Literal@89..92
-- CHECK-NEXT: CharacterLiteral@89..92 '1'
-- CHECK-NEXT: After@93..98 after
-- CHECK-NEXT: PhysicalLiteral@99..104
-- CHECK-NEXT: DecimalLiteral@99..101 10
-- CHECK-NEXT: SimpleName@102..104
-- CHECK-NEXT: Identifier@102..104 ns
-- CHECK-NEXT: Semicolon@104..105 ;
-- CHECK-NEXT: SimpleSignalAssignment@110..131
-- CHECK-NEXT: SimpleName@110..111
-- CHECK-NEXT: Identifier@110..111 b
-- CHECK-NEXT: LessEqual@112..114 <=
-- CHECK-NEXT: Waveform@115..130
-- CHECK-NEXT: WaveformElement@115..130
-- CHECK-NEXT: Literal@115..119
-- CHECK-NEXT: Null@115..119 null
-- CHECK-NEXT: After@120..125 after
-- CHECK-NEXT: PhysicalLiteral@126..130
-- CHECK-NEXT: DecimalLiteral@126..127 2
-- CHECK-NEXT: SimpleName@128..130
-- CHECK-NEXT: Identifier@128..130 ns
-- CHECK-NEXT: Semicolon@130..131 ;
-- CHECK-NEXT: WaitStatement@136..141
-- CHECK-NEXT: Wait@136..140 wait
-- CHECK-NEXT: Semicolon@140..141 ;
