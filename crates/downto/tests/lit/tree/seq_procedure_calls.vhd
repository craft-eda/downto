architecture a of e is
begin
  process begin
    tick;
    step(1);
    work.util.log(msg => "x", level => 2);
    write(l, string'("abc"));
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..150
-- CHECK-NEXT: ProcedureCallStatement@49..54
-- CHECK-NEXT: SimpleName@49..53
-- CHECK-NEXT: Identifier@49..53 tick
-- CHECK-NEXT: Semicolon@53..54 ;
-- CHECK-NEXT: ProcedureCallStatement@59..67
-- CHECK-NEXT: Application@59..66
-- CHECK-NEXT: SimpleName@59..63
-- CHECK-NEXT: Identifier@59..63 step
-- CHECK-NEXT: AssociationList@63..66
-- CHECK-NEXT: LeftParen@63..64 (
-- CHECK-NEXT: AssociationElement@64..65
-- CHECK-NEXT: Literal@64..65
-- CHECK-NEXT: DecimalLiteral@64..65 1
-- CHECK-NEXT: RightParen@65..66 )
-- CHECK-NEXT: Semicolon@66..67 ;
-- CHECK-NEXT: ProcedureCallStatement@72..110
-- CHECK-NEXT: Application@72..109
-- CHECK-NEXT: SelectedName@72..85
-- CHECK-NEXT: SelectedName@72..81
-- CHECK-NEXT: SimpleName@72..76
-- CHECK-NEXT: Identifier@72..76 work
-- CHECK-NEXT: Dot@76..77 .
-- CHECK-NEXT: Identifier@77..81 util
-- CHECK-NEXT: Dot@81..82 .
-- CHECK-NEXT: Identifier@82..85 log
-- CHECK-NEXT: AssociationList@85..109
-- CHECK-NEXT: LeftParen@85..86 (
-- CHECK-NEXT: AssociationElement@86..96
-- CHECK-NEXT: Formal@86..89
-- CHECK-NEXT: SimpleName@86..89
-- CHECK-NEXT: Identifier@86..89 msg
-- CHECK-NEXT: Arrow@90..92 =>
-- CHECK-NEXT: Literal@93..96
-- CHECK-NEXT: StringLiteral@93..96 "x"
-- CHECK-NEXT: Comma@96..97 ,
-- CHECK-NEXT: AssociationElement@98..108
-- CHECK-NEXT: Formal@98..103
-- CHECK-NEXT: SimpleName@98..103
-- CHECK-NEXT: Identifier@98..103 level
-- CHECK-NEXT: Arrow@104..106 =>
-- CHECK-NEXT: Literal@107..108
-- CHECK-NEXT: DecimalLiteral@107..108 2
-- CHECK-NEXT: RightParen@108..109 )
-- CHECK-NEXT: Semicolon@109..110 ;
-- CHECK-NEXT: ProcedureCallStatement@115..140
-- CHECK-NEXT: Application@115..139
-- CHECK-NEXT: SimpleName@115..120
-- CHECK-NEXT: Identifier@115..120 write
-- CHECK-NEXT: AssociationList@120..139
-- CHECK-NEXT: LeftParen@120..121 (
-- CHECK-NEXT: AssociationElement@121..122
-- CHECK-NEXT: SimpleName@121..122
-- CHECK-NEXT: Identifier@121..122 l
-- CHECK-NEXT: Comma@122..123 ,
-- CHECK-NEXT: AssociationElement@124..138
-- CHECK-NEXT: QualifiedExpr@124..138
-- CHECK-NEXT: SimpleName@124..130
-- CHECK-NEXT: Identifier@124..130 string
-- CHECK-NEXT: Tick@130..131 '
-- CHECK-NEXT: ParenExpr@131..138
-- CHECK-NEXT: LeftParen@131..132 (
-- CHECK-NEXT: Literal@132..137
-- CHECK-NEXT: StringLiteral@132..137 "abc"
-- CHECK-NEXT: RightParen@137..138 )
-- CHECK-NEXT: RightParen@138..139 )
-- CHECK-NEXT: Semicolon@139..140 ;
-- CHECK-NEXT: WaitStatement@145..150
-- CHECK-NEXT: Wait@145..149 wait
-- CHECK-NEXT: Semicolon@149..150 ;
