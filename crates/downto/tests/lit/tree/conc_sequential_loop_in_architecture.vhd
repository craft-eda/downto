entity e is end;
architecture a of e is
  signal s : bit;
begin
  l: for i in 0 to 3 loop
    s <= '1';
  end loop;
  s <= '0';
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@66..127
-- CHECK-NEXT: Error@66..115
-- CHECK-NEXT: Label@66..68
-- CHECK-NEXT: DefiningName@66..67
-- CHECK-NEXT: Identifier@66..67 l
-- CHECK-NEXT: Colon@67..68 :
-- CHECK-NEXT: For@69..72 for
-- CHECK-NEXT: Identifier@73..74 i
-- CHECK-NEXT: In@75..77 in
-- CHECK-NEXT: DecimalLiteral@78..79 0
-- CHECK-NEXT: To@80..82 to
-- CHECK-NEXT: DecimalLiteral@83..84 3
-- CHECK-NEXT: Loop@85..89 loop
-- CHECK-NEXT: Identifier@94..95 s
-- CHECK-NEXT: LessEqual@96..98 <=
-- CHECK-NEXT: CharacterLiteral@99..102 '1'
-- CHECK-NEXT: Semicolon@102..103 ;
-- CHECK-NEXT: End@106..109 end
-- CHECK-NEXT: Loop@110..114 loop
-- CHECK-NEXT: Semicolon@114..115 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@118..127
-- CHECK-NEXT: SimpleName@118..119
-- CHECK-NEXT: Identifier@118..119 s
-- CHECK-NEXT: LessEqual@120..122 <=
-- CHECK-NEXT: Waveform@123..126
-- CHECK-NEXT: WaveformElement@123..126
-- CHECK-NEXT: Literal@123..126
-- CHECK-NEXT: CharacterLiteral@123..126 '0'
-- CHECK-NEXT: Semicolon@126..127 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:69..72: error[DT0101]: a sequential statement is not allowed in a concurrent statement part
-- CHECK-NOT: error[
