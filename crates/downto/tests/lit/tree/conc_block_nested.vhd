architecture a of e is
begin
  outer: block
  begin
    mid: block
    begin
      inner: block
      begin
        z <= '1';
      end block inner;
    end block mid;
  end block outer;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..186
-- CHECK-NEXT: BlockStatement@31..186
-- CHECK-NEXT: Label@31..37
-- CHECK-NEXT: DefiningName@31..36
-- CHECK-NEXT: Identifier@31..36 outer
-- CHECK-NEXT: Colon@36..37 :
-- CHECK-NEXT: Block@38..43 block
-- CHECK-NEXT: DeclarativePart@46..46
-- CHECK-NEXT: Begin@46..51 begin
-- CHECK-NEXT: ConcurrentStatements@56..167
-- CHECK-NEXT: BlockStatement@56..167
-- CHECK-NEXT: Label@56..60
-- CHECK-NEXT: DefiningName@56..59
-- CHECK-NEXT: Identifier@56..59 mid
-- CHECK-NEXT: Colon@59..60 :
-- CHECK-NEXT: Block@61..66 block
-- CHECK-NEXT: DeclarativePart@71..71
-- CHECK-NEXT: Begin@71..76 begin
-- CHECK-NEXT: ConcurrentStatements@83..148
-- CHECK-NEXT: BlockStatement@83..148
-- CHECK-NEXT: Label@83..89
-- CHECK-NEXT: DefiningName@83..88
-- CHECK-NEXT: Identifier@83..88 inner
-- CHECK-NEXT: Colon@88..89 :
-- CHECK-NEXT: Block@90..95 block
-- CHECK-NEXT: DeclarativePart@102..102
-- CHECK-NEXT: Begin@102..107 begin
-- CHECK-NEXT: ConcurrentStatements@116..125
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@116..125
-- CHECK-NEXT: SimpleName@116..117
-- CHECK-NEXT: Identifier@116..117 z
-- CHECK-NEXT: LessEqual@118..120 <=
-- CHECK-NEXT: Waveform@121..124
-- CHECK-NEXT: WaveformElement@121..124
-- CHECK-NEXT: Literal@121..124
-- CHECK-NEXT: CharacterLiteral@121..124 '1'
-- CHECK-NEXT: Semicolon@124..125 ;
-- CHECK-NEXT: End@132..135 end
-- CHECK-NEXT: Block@136..141 block
-- CHECK-NEXT: ClosingName@142..147
-- CHECK-NEXT: Identifier@142..147 inner
-- CHECK-NEXT: Semicolon@147..148 ;
-- CHECK-NEXT: End@153..156 end
-- CHECK-NEXT: Block@157..162 block
-- CHECK-NEXT: ClosingName@163..166
-- CHECK-NEXT: Identifier@163..166 mid
-- CHECK-NEXT: Semicolon@166..167 ;
-- CHECK-NEXT: End@170..173 end
-- CHECK-NEXT: Block@174..179 block
-- CHECK-NEXT: ClosingName@180..185
-- CHECK-NEXT: Identifier@180..185 outer
-- CHECK-NEXT: Semicolon@185..186 ;
