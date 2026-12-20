architecture a of e is
begin
  (carry, sum) <= ('0' & a) + b;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..61
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@31..61
-- CHECK-NEXT: Aggregate@31..43
-- CHECK-NEXT: LeftParen@31..32 (
-- CHECK-NEXT: ElementAssociation@32..37
-- CHECK-NEXT: SimpleName@32..37
-- CHECK-NEXT: Identifier@32..37 carry
-- CHECK-NEXT: Comma@37..38 ,
-- CHECK-NEXT: ElementAssociation@39..42
-- CHECK-NEXT: SimpleName@39..42
-- CHECK-NEXT: Identifier@39..42 sum
-- CHECK-NEXT: RightParen@42..43 )
-- CHECK-NEXT: LessEqual@44..46 <=
-- CHECK-NEXT: Waveform@47..60
-- CHECK-NEXT: WaveformElement@47..60
-- CHECK-NEXT: BinaryExpr@47..60
-- CHECK-NEXT: ParenExpr@47..56
-- CHECK-NEXT: LeftParen@47..48 (
-- CHECK-NEXT: BinaryExpr@48..55
-- CHECK-NEXT: Literal@48..51
-- CHECK-NEXT: CharacterLiteral@48..51 '0'
-- CHECK-NEXT: Ampersand@52..53 &
-- CHECK-NEXT: SimpleName@54..55
-- CHECK-NEXT: Identifier@54..55 a
-- CHECK-NEXT: RightParen@55..56 )
-- CHECK-NEXT: Plus@57..58 +
-- CHECK-NEXT: SimpleName@59..60
-- CHECK-NEXT: Identifier@59..60 b
-- CHECK-NEXT: Semicolon@60..61 ;
