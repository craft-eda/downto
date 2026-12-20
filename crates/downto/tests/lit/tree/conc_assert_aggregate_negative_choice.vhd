entity e is end;
architecture a of e is
  type ia is array (integer range <>) of bit;
  signal v : ia(-1 to 1);
begin
  assert v = ia'(0 | -1 => '1', 1 => '0');
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@120..160
-- CHECK-NEXT: ConcurrentAssertion@120..160
-- CHECK-NEXT: Assert@120..126 assert
-- CHECK-NEXT: BinaryExpr@127..159
-- CHECK-NEXT: SimpleName@127..128
-- CHECK-NEXT: Identifier@127..128 v
-- CHECK-NEXT: Equal@129..130 =
-- CHECK-NEXT: QualifiedExpr@131..159
-- CHECK-NEXT: SimpleName@131..133
-- CHECK-NEXT: Identifier@131..133 ia
-- CHECK-NEXT: Tick@133..134 '
-- CHECK-NEXT: Aggregate@134..159
-- CHECK-NEXT: LeftParen@134..135 (
-- CHECK-NEXT: ElementAssociation@135..148
-- CHECK-NEXT: Choices@135..141
-- CHECK-NEXT: Literal@135..136
-- CHECK-NEXT: DecimalLiteral@135..136 0
-- CHECK-NEXT: Bar@137..138 |
-- CHECK-NEXT: PrefixExpr@139..141
-- CHECK-NEXT: Minus@139..140 -
-- CHECK-NEXT: Literal@140..141
-- CHECK-NEXT: DecimalLiteral@140..141 1
-- CHECK-NEXT: Arrow@142..144 =>
-- CHECK-NEXT: Literal@145..148
-- CHECK-NEXT: CharacterLiteral@145..148 '1'
-- CHECK-NEXT: Comma@148..149 ,
-- CHECK-NEXT: ElementAssociation@150..158
-- CHECK-NEXT: Choices@150..151
-- CHECK-NEXT: Literal@150..151
-- CHECK-NEXT: DecimalLiteral@150..151 1
-- CHECK-NEXT: Arrow@152..154 =>
-- CHECK-NEXT: Literal@155..158
-- CHECK-NEXT: CharacterLiteral@155..158 '0'
-- CHECK-NEXT: RightParen@158..159 )
-- CHECK-NEXT: Semicolon@159..160 ;
