package body p is
  function f(x : integer) return integer is
  begin
    return x + 1;
  end function;
  procedure q is
  begin
    return;
  end procedure;
end package body;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: DeclarativePart@20..157
-- CHECK-NEXT: SubprogramBody@20..103
-- CHECK-NEXT: SubprogramSpecification@20..58
-- CHECK-NEXT: Function@20..28 function
-- CHECK-NEXT: DefiningName@29..30
-- CHECK-NEXT: Identifier@29..30 f
-- CHECK-NEXT: ParameterList@30..43
-- CHECK-NEXT: InterfaceList@30..43
-- CHECK-NEXT: LeftParen@30..31 (
-- CHECK-NEXT: InterfaceObjectDeclaration@31..42
-- CHECK-NEXT: IdentifierList@31..32
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 x
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: SubtypeIndication@35..42
-- CHECK-NEXT: SimpleName@35..42
-- CHECK-NEXT: Identifier@35..42 integer
-- CHECK-NEXT: RightParen@42..43 )
-- CHECK-NEXT: Return@44..50 return
-- CHECK-NEXT: SimpleName@51..58
-- CHECK-NEXT: Identifier@51..58 integer
-- CHECK-NEXT: Is@59..61 is
-- CHECK-NEXT: DeclarativePart@64..64
-- CHECK-NEXT: Begin@64..69 begin
-- CHECK-NEXT: SequentialStatements@74..87
-- CHECK-NEXT: ReturnStatement@74..87
-- CHECK-NEXT: Return@74..80 return
-- CHECK-NEXT: BinaryExpr@81..86
-- CHECK-NEXT: SimpleName@81..82
-- CHECK-NEXT: Identifier@81..82 x
-- CHECK-NEXT: Plus@83..84 +
-- CHECK-NEXT: Literal@85..86
-- CHECK-NEXT: DecimalLiteral@85..86 1
-- CHECK-NEXT: Semicolon@86..87 ;
-- CHECK-NEXT: End@90..93 end
-- CHECK-NEXT: Function@94..102 function
-- CHECK-NEXT: Semicolon@102..103 ;
-- CHECK-NEXT: SubprogramBody@106..157
-- CHECK-NEXT: SubprogramSpecification@106..117
-- CHECK-NEXT: Procedure@106..115 procedure
-- CHECK-NEXT: DefiningName@116..117
-- CHECK-NEXT: Identifier@116..117 q
-- CHECK-NEXT: Is@118..120 is
-- CHECK-NEXT: DeclarativePart@123..123
-- CHECK-NEXT: Begin@123..128 begin
-- CHECK-NEXT: SequentialStatements@133..140
-- CHECK-NEXT: ReturnStatement@133..140
-- CHECK-NEXT: Return@133..139 return
-- CHECK-NEXT: Semicolon@139..140 ;
-- CHECK-NEXT: End@143..146 end
-- CHECK-NEXT: Procedure@147..156 procedure
-- CHECK-NEXT: Semicolon@156..157 ;
