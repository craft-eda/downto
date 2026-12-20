architecture a of e is
begin
  u1: cell port map (
    a,
    b => open,
    c(0) => x,
    c(1 to 2) => y(3 downto 2),
    to_integer(d) => count,
    e => std_logic_vector(v),
    f => inertial g and h,
    k => "0101"
  );
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: PortMapAspect@40..224
-- CHECK-NEXT: Port@40..44 port
-- CHECK-NEXT: Map@45..48 map
-- CHECK-NEXT: AssociationList@49..224
-- CHECK-NEXT: LeftParen@49..50 (
-- CHECK-NEXT: AssociationElement@55..56
-- CHECK-NEXT: SimpleName@55..56
-- CHECK-NEXT: Identifier@55..56 a
-- CHECK-NEXT: Comma@56..57 ,
-- CHECK-NEXT: AssociationElement@62..71
-- CHECK-NEXT: Formal@62..63
-- CHECK-NEXT: SimpleName@62..63
-- CHECK-NEXT: Identifier@62..63 b
-- CHECK-NEXT: Arrow@64..66 =>
-- CHECK-NEXT: Open@67..71 open
-- CHECK-NEXT: Comma@71..72 ,
-- CHECK-NEXT: AssociationElement@77..86
-- CHECK-NEXT: Formal@77..81
-- CHECK-NEXT: Application@77..81
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 c
-- CHECK-NEXT: AssociationList@78..81
-- CHECK-NEXT: LeftParen@78..79 (
-- CHECK-NEXT: AssociationElement@79..80
-- CHECK-NEXT: Literal@79..80
-- CHECK-NEXT: DecimalLiteral@79..80 0
-- CHECK-NEXT: RightParen@80..81 )
-- CHECK-NEXT: Arrow@82..84 =>
-- CHECK-NEXT: SimpleName@85..86
-- CHECK-NEXT: Identifier@85..86 x
-- CHECK-NEXT: Comma@86..87 ,
-- CHECK-NEXT: AssociationElement@92..118
-- CHECK-NEXT: Formal@92..101
-- CHECK-NEXT: Application@92..101
-- CHECK-NEXT: SimpleName@92..93
-- CHECK-NEXT: Identifier@92..93 c
-- CHECK-NEXT: AssociationList@93..101
-- CHECK-NEXT: LeftParen@93..94 (
-- CHECK-NEXT: AssociationElement@94..100
-- CHECK-NEXT: RangeExpr@94..100
-- CHECK-NEXT: Literal@94..95
-- CHECK-NEXT: DecimalLiteral@94..95 1
-- CHECK-NEXT: To@96..98 to
-- CHECK-NEXT: Literal@99..100
-- CHECK-NEXT: DecimalLiteral@99..100 2
-- CHECK-NEXT: RightParen@100..101 )
-- CHECK-NEXT: Arrow@102..104 =>
-- CHECK-NEXT: Application@105..118
-- CHECK-NEXT: SimpleName@105..106
-- CHECK-NEXT: Identifier@105..106 y
-- CHECK-NEXT: AssociationList@106..118
-- CHECK-NEXT: LeftParen@106..107 (
-- CHECK-NEXT: AssociationElement@107..117
-- CHECK-NEXT: RangeExpr@107..117
-- CHECK-NEXT: Literal@107..108
-- CHECK-NEXT: DecimalLiteral@107..108 3
-- CHECK-NEXT: Downto@109..115 downto
-- CHECK-NEXT: Literal@116..117
-- CHECK-NEXT: DecimalLiteral@116..117 2
-- CHECK-NEXT: RightParen@117..118 )
-- CHECK-NEXT: Comma@118..119 ,
-- CHECK-NEXT: AssociationElement@124..146
-- CHECK-NEXT: Formal@124..137
-- CHECK-NEXT: Application@124..137
-- CHECK-NEXT: SimpleName@124..134
-- CHECK-NEXT: Identifier@124..134 to_integer
-- CHECK-NEXT: AssociationList@134..137
-- CHECK-NEXT: LeftParen@134..135 (
-- CHECK-NEXT: AssociationElement@135..136
-- CHECK-NEXT: SimpleName@135..136
-- CHECK-NEXT: Identifier@135..136 d
-- CHECK-NEXT: RightParen@136..137 )
-- CHECK-NEXT: Arrow@138..140 =>
-- CHECK-NEXT: SimpleName@141..146
-- CHECK-NEXT: Identifier@141..146 count
-- CHECK-NEXT: Comma@146..147 ,
-- CHECK-NEXT: AssociationElement@152..176
-- CHECK-NEXT: Formal@152..153
-- CHECK-NEXT: SimpleName@152..153
-- CHECK-NEXT: Identifier@152..153 e
-- CHECK-NEXT: Arrow@154..156 =>
-- CHECK-NEXT: Application@157..176
-- CHECK-NEXT: SimpleName@157..173
-- CHECK-NEXT: Identifier@157..173 std_logic_vector
-- CHECK-NEXT: AssociationList@173..176
-- CHECK-NEXT: LeftParen@173..174 (
-- CHECK-NEXT: AssociationElement@174..175
-- CHECK-NEXT: SimpleName@174..175
-- CHECK-NEXT: Identifier@174..175 v
-- CHECK-NEXT: RightParen@175..176 )
-- CHECK-NEXT: Comma@176..177 ,
-- CHECK-NEXT: AssociationElement@182..203
-- CHECK-NEXT: Formal@182..183
-- CHECK-NEXT: SimpleName@182..183
-- CHECK-NEXT: Identifier@182..183 f
-- CHECK-NEXT: Arrow@184..186 =>
-- CHECK-NEXT: Inertial@187..195 inertial
-- CHECK-NEXT: BinaryExpr@196..203
-- CHECK-NEXT: SimpleName@196..197
-- CHECK-NEXT: Identifier@196..197 g
-- CHECK-NEXT: And@198..201 and
-- CHECK-NEXT: SimpleName@202..203
-- CHECK-NEXT: Identifier@202..203 h
-- CHECK-NEXT: Comma@203..204 ,
-- CHECK-NEXT: AssociationElement@209..220
-- CHECK-NEXT: Formal@209..210
-- CHECK-NEXT: SimpleName@209..210
-- CHECK-NEXT: Identifier@209..210 k
-- CHECK-NEXT: Arrow@211..213 =>
-- CHECK-NEXT: Literal@214..220
-- CHECK-NEXT: StringLiteral@214..220 "0101"
-- CHECK-NEXT: RightParen@223..224 )
