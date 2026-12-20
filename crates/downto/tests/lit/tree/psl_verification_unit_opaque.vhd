vunit v (top) {
  default clock is rising_edge(clk);
  assert always (a -> next b);
}
entity e is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: VerificationUnit@0..85
-- CHECK-NEXT: Vunit@0..5 vunit
-- CHECK-NEXT: Identifier@6..7 v
-- CHECK-NEXT: LeftParen@8..9 (
-- CHECK-NEXT: Identifier@9..12 top
-- CHECK-NEXT: RightParen@12..13 )
-- CHECK-NEXT: LeftBrace@14..15 {
-- CHECK-NEXT: Default@18..25 default
-- CHECK-NEXT: Identifier@26..31 clock
-- CHECK-NEXT: Is@32..34 is
-- CHECK-NEXT: Identifier@35..46 rising_edge
-- CHECK-NEXT: LeftParen@46..47 (
-- CHECK-NEXT: Identifier@47..50 clk
-- CHECK-NEXT: RightParen@50..51 )
-- CHECK-NEXT: Semicolon@51..52 ;
-- CHECK-NEXT: Assert@55..61 assert
-- CHECK-NEXT: Identifier@62..68 always
-- CHECK-NEXT: LeftParen@69..70 (
-- CHECK-NEXT: Identifier@70..71 a
-- CHECK-NEXT: Minus@72..73 -
-- CHECK-NEXT: Greater@73..74 >
-- CHECK-NEXT: Next@75..79 next
-- CHECK-NEXT: Identifier@80..81 b
-- CHECK-NEXT: RightParen@81..82 )
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: RightBrace@84..85 }
-- CHECK: EntityDeclaration@86..102
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
