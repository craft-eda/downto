architecture a of e is
begin
  process
    variable v : integer;
  begin
    v := 1;
    arr(3) := '1';
    arr(7 downto 4) := x"A";
    rec.field := v + 1;
    ptr.all := 0;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@77..184
-- CHECK-NEXT: SimpleVariableAssignment@77..84
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 v
-- CHECK-NEXT: Assign@79..81 :=
-- CHECK-NEXT: Literal@82..83
-- CHECK-NEXT: DecimalLiteral@82..83 1
-- CHECK-NEXT: Semicolon@83..84 ;
-- CHECK-NEXT: SimpleVariableAssignment@89..103
-- CHECK-NEXT: Application@89..95
-- CHECK-NEXT: SimpleName@89..92
-- CHECK-NEXT: Identifier@89..92 arr
-- CHECK-NEXT: AssociationList@92..95
-- CHECK-NEXT: LeftParen@92..93 (
-- CHECK-NEXT: AssociationElement@93..94
-- CHECK-NEXT: Literal@93..94
-- CHECK-NEXT: DecimalLiteral@93..94 3
-- CHECK-NEXT: RightParen@94..95 )
-- CHECK-NEXT: Assign@96..98 :=
-- CHECK-NEXT: Literal@99..102
-- CHECK-NEXT: CharacterLiteral@99..102 '1'
-- CHECK-NEXT: Semicolon@102..103 ;
-- CHECK-NEXT: SimpleVariableAssignment@108..132
-- CHECK-NEXT: Application@108..123
-- CHECK-NEXT: SimpleName@108..111
-- CHECK-NEXT: Identifier@108..111 arr
-- CHECK-NEXT: AssociationList@111..123
-- CHECK-NEXT: LeftParen@111..112 (
-- CHECK-NEXT: AssociationElement@112..122
-- CHECK-NEXT: RangeExpr@112..122
-- CHECK-NEXT: Literal@112..113
-- CHECK-NEXT: DecimalLiteral@112..113 7
-- CHECK-NEXT: Downto@114..120 downto
-- CHECK-NEXT: Literal@121..122
-- CHECK-NEXT: DecimalLiteral@121..122 4
-- CHECK-NEXT: RightParen@122..123 )
-- CHECK-NEXT: Assign@124..126 :=
-- CHECK-NEXT: Literal@127..131
-- CHECK-NEXT: BitStringLiteral@127..131 x"A"
-- CHECK-NEXT: Semicolon@131..132 ;
-- CHECK-NEXT: SimpleVariableAssignment@137..156
-- CHECK-NEXT: SelectedName@137..146
-- CHECK-NEXT: SimpleName@137..140
-- CHECK-NEXT: Identifier@137..140 rec
-- CHECK-NEXT: Dot@140..141 .
-- CHECK-NEXT: Identifier@141..146 field
-- CHECK-NEXT: Assign@147..149 :=
-- CHECK-NEXT: BinaryExpr@150..155
-- CHECK-NEXT: SimpleName@150..151
-- CHECK-NEXT: Identifier@150..151 v
-- CHECK-NEXT: Plus@152..153 +
-- CHECK-NEXT: Literal@154..155
-- CHECK-NEXT: DecimalLiteral@154..155 1
-- CHECK-NEXT: Semicolon@155..156 ;
-- CHECK-NEXT: SimpleVariableAssignment@161..174
-- CHECK-NEXT: SelectedName@161..168
-- CHECK-NEXT: SimpleName@161..164
-- CHECK-NEXT: Identifier@161..164 ptr
-- CHECK-NEXT: Dot@164..165 .
-- CHECK-NEXT: All@165..168 all
-- CHECK-NEXT: Assign@169..171 :=
-- CHECK-NEXT: Literal@172..173
-- CHECK-NEXT: DecimalLiteral@172..173 0
-- CHECK-NEXT: Semicolon@173..174 ;
-- CHECK-NEXT: WaitStatement@179..184
-- CHECK-NEXT: Wait@179..183 wait
-- CHECK-NEXT: Semicolon@183..184 ;
