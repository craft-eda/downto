architecture a of e is
begin
  latch: block (clk = '1' and not clk'stable)
  begin
    q <= guarded d;
  end block latch;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..121
-- CHECK-NEXT: BlockStatement@31..121
-- CHECK-NEXT: Label@31..37
-- CHECK-NEXT: DefiningName@31..36
-- CHECK-NEXT: Identifier@31..36 latch
-- CHECK-NEXT: Colon@36..37 :
-- CHECK-NEXT: Block@38..43 block
-- CHECK-NEXT: LeftParen@44..45 (
-- CHECK-NEXT: BinaryExpr@45..73
-- CHECK-NEXT: BinaryExpr@45..54
-- CHECK-NEXT: SimpleName@45..48
-- CHECK-NEXT: Identifier@45..48 clk
-- CHECK-NEXT: Equal@49..50 =
-- CHECK-NEXT: Literal@51..54
-- CHECK-NEXT: CharacterLiteral@51..54 '1'
-- CHECK-NEXT: And@55..58 and
-- CHECK-NEXT: PrefixExpr@59..73
-- CHECK-NEXT: Not@59..62 not
-- CHECK-NEXT: AttributeName@63..73
-- CHECK-NEXT: SimpleName@63..66
-- CHECK-NEXT: Identifier@63..66 clk
-- CHECK-NEXT: Tick@66..67 '
-- CHECK-NEXT: Identifier@67..73 stable
-- CHECK-NEXT: RightParen@73..74 )
-- CHECK-NEXT: DeclarativePart@77..77
-- CHECK-NEXT: Begin@77..82 begin
-- CHECK-NEXT: ConcurrentStatements@87..102
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@87..102
-- CHECK-NEXT: SimpleName@87..88
-- CHECK-NEXT: Identifier@87..88 q
-- CHECK-NEXT: LessEqual@89..91 <=
-- CHECK-NEXT: Guarded@92..99 guarded
-- CHECK-NEXT: Waveform@100..101
-- CHECK-NEXT: WaveformElement@100..101
-- CHECK-NEXT: SimpleName@100..101
-- CHECK-NEXT: Identifier@100..101 d
-- CHECK-NEXT: Semicolon@101..102 ;
-- CHECK-NEXT: End@105..108 end
-- CHECK-NEXT: Block@109..114 block
-- CHECK-NEXT: ClosingName@115..120
-- CHECK-NEXT: Identifier@115..120 latch
-- CHECK-NEXT: Semicolon@120..121 ;
