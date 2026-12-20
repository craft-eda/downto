architecture a of e is
begin
  process (clk) begin
    if rst = '1' then
      q <= '0';
    elsif rising_edge(clk) then
      q <= d;
    else
      null;
    end if;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@55..167
-- CHECK-NEXT: IfStatement@55..167
-- CHECK-NEXT: IfBranch@55..88
-- CHECK-NEXT: If@55..57 if
-- CHECK-NEXT: BinaryExpr@58..67
-- CHECK-NEXT: SimpleName@58..61
-- CHECK-NEXT: Identifier@58..61 rst
-- CHECK-NEXT: Equal@62..63 =
-- CHECK-NEXT: Literal@64..67
-- CHECK-NEXT: CharacterLiteral@64..67 '1'
-- CHECK-NEXT: Then@68..72 then
-- CHECK-NEXT: SequentialStatements@79..88
-- CHECK-NEXT: SimpleSignalAssignment@79..88
-- CHECK-NEXT: SimpleName@79..80
-- CHECK-NEXT: Identifier@79..80 q
-- CHECK-NEXT: LessEqual@81..83 <=
-- CHECK-NEXT: Waveform@84..87
-- CHECK-NEXT: WaveformElement@84..87
-- CHECK-NEXT: Literal@84..87
-- CHECK-NEXT: CharacterLiteral@84..87 '0'
-- CHECK-NEXT: Semicolon@87..88 ;
-- CHECK-NEXT: IfBranch@93..134
-- CHECK-NEXT: Elsif@93..98 elsif
-- CHECK-NEXT: Application@99..115
-- CHECK-NEXT: SimpleName@99..110
-- CHECK-NEXT: Identifier@99..110 rising_edge
-- CHECK-NEXT: AssociationList@110..115
-- CHECK-NEXT: LeftParen@110..111 (
-- CHECK-NEXT: AssociationElement@111..114
-- CHECK-NEXT: SimpleName@111..114
-- CHECK-NEXT: Identifier@111..114 clk
-- CHECK-NEXT: RightParen@114..115 )
-- CHECK-NEXT: Then@116..120 then
-- CHECK-NEXT: SequentialStatements@127..134
-- CHECK-NEXT: SimpleSignalAssignment@127..134
-- CHECK-NEXT: SimpleName@127..128
-- CHECK-NEXT: Identifier@127..128 q
-- CHECK-NEXT: LessEqual@129..131 <=
-- CHECK-NEXT: Waveform@132..133
-- CHECK-NEXT: WaveformElement@132..133
-- CHECK-NEXT: SimpleName@132..133
-- CHECK-NEXT: Identifier@132..133 d
-- CHECK-NEXT: Semicolon@133..134 ;
-- CHECK-NEXT: IfBranch@139..155
-- CHECK-NEXT: Else@139..143 else
-- CHECK-NEXT: SequentialStatements@150..155
-- CHECK-NEXT: NullStatement@150..155
-- CHECK-NEXT: Null@150..154 null
-- CHECK-NEXT: Semicolon@154..155 ;
-- CHECK-NEXT: End@160..163 end
-- CHECK-NEXT: If@164..166 if
-- CHECK-NEXT: Semicolon@166..167 ;
