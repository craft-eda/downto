architecture a of e is
begin
  assert (req |=> ack) @rising_edge(clk);
  assert {a; b[+]} |-> {c};
  y <= a;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..108
-- CHECK-NEXT: PslDirective@31..70
-- CHECK-NEXT: Assert@31..37 assert
-- CHECK-NEXT: LeftParen@38..39 (
-- CHECK-NEXT: Identifier@39..42 req
-- CHECK-NEXT: Bar@43..44 |
-- CHECK-NEXT: Arrow@44..46 =>
-- CHECK-NEXT: Identifier@47..50 ack
-- CHECK-NEXT: RightParen@50..51 )
-- CHECK-NEXT: At@52..53 @
-- CHECK-NEXT: Identifier@53..64 rising_edge
-- CHECK-NEXT: LeftParen@64..65 (
-- CHECK-NEXT: Identifier@65..68 clk
-- CHECK-NEXT: RightParen@68..69 )
-- CHECK-NEXT: Semicolon@69..70 ;
-- CHECK-NEXT: PslDirective@73..98
-- CHECK-NEXT: Assert@73..79 assert
-- CHECK-NEXT: LeftBrace@80..81 {
-- CHECK-NEXT: Identifier@81..82 a
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: Identifier@84..85 b
-- CHECK-NEXT: LeftBracket@85..86 [
-- CHECK-NEXT: Plus@86..87 +
-- CHECK-NEXT: RightBracket@87..88 ]
-- CHECK-NEXT: RightBrace@88..89 }
-- CHECK-NEXT: Bar@90..91 |
-- CHECK-NEXT: Minus@91..92 -
-- CHECK-NEXT: Greater@92..93 >
-- CHECK-NEXT: LeftBrace@94..95 {
-- CHECK-NEXT: Identifier@95..96 c
-- CHECK-NEXT: RightBrace@96..97 }
-- CHECK-NEXT: Semicolon@97..98 ;
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@101..108
-- CHECK-NEXT: SimpleName@101..102
-- CHECK-NEXT: Identifier@101..102 y
-- CHECK-NEXT: LessEqual@103..105 <=
-- CHECK-NEXT: Waveform@106..107
-- CHECK-NEXT: WaveformElement@106..107
-- CHECK-NEXT: SimpleName@106..107
-- CHECK-NEXT: Identifier@106..107 a
-- CHECK-NEXT: Semicolon@107..108 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..37: error[DT0108]: PSL directives are not supported yet
-- CHECK: input.vhd:73..79: error[DT0108]: PSL directives are not supported yet
-- CHECK-NOT: error[
