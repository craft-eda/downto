architecture a of e is
begin
  process begin
    (q, r) := divide(a, b);
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..82
-- CHECK-NEXT: SimpleVariableAssignment@49..72
-- CHECK-NEXT: Aggregate@49..55
-- CHECK-NEXT: LeftParen@49..50 (
-- CHECK-NEXT: ElementAssociation@50..51
-- CHECK-NEXT: SimpleName@50..51
-- CHECK-NEXT: Identifier@50..51 q
-- CHECK-NEXT: Comma@51..52 ,
-- CHECK-NEXT: ElementAssociation@53..54
-- CHECK-NEXT: SimpleName@53..54
-- CHECK-NEXT: Identifier@53..54 r
-- CHECK-NEXT: RightParen@54..55 )
-- CHECK-NEXT: Assign@56..58 :=
-- CHECK-NEXT: Application@59..71
-- CHECK-NEXT: SimpleName@59..65
-- CHECK-NEXT: Identifier@59..65 divide
-- CHECK-NEXT: AssociationList@65..71
-- CHECK-NEXT: LeftParen@65..66 (
-- CHECK-NEXT: AssociationElement@66..67
-- CHECK-NEXT: SimpleName@66..67
-- CHECK-NEXT: Identifier@66..67 a
-- CHECK-NEXT: Comma@67..68 ,
-- CHECK-NEXT: AssociationElement@69..70
-- CHECK-NEXT: SimpleName@69..70
-- CHECK-NEXT: Identifier@69..70 b
-- CHECK-NEXT: RightParen@70..71 )
-- CHECK-NEXT: Semicolon@71..72 ;
-- CHECK-NEXT: WaitStatement@77..82
-- CHECK-NEXT: Wait@77..81 wait
-- CHECK-NEXT: Semicolon@81..82 ;
