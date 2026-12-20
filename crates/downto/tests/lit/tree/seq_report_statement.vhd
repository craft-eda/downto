architecture a of e is
begin
  process begin
    report "hello";
    report "value " & integer'image(v) severity note;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..128
-- CHECK-NEXT: ReportStatement@49..64
-- CHECK-NEXT: Report@49..55 report
-- CHECK-NEXT: Literal@56..63
-- CHECK-NEXT: StringLiteral@56..63 "hello"
-- CHECK-NEXT: Semicolon@63..64 ;
-- CHECK-NEXT: ReportStatement@69..118
-- CHECK-NEXT: Report@69..75 report
-- CHECK-NEXT: BinaryExpr@76..103
-- CHECK-NEXT: Literal@76..84
-- CHECK-NEXT: StringLiteral@76..84 "value "
-- CHECK-NEXT: Ampersand@85..86 &
-- CHECK-NEXT: Application@87..103
-- CHECK-NEXT: AttributeName@87..100
-- CHECK-NEXT: SimpleName@87..94
-- CHECK-NEXT: Identifier@87..94 integer
-- CHECK-NEXT: Tick@94..95 '
-- CHECK-NEXT: Identifier@95..100 image
-- CHECK-NEXT: AssociationList@100..103
-- CHECK-NEXT: LeftParen@100..101 (
-- CHECK-NEXT: AssociationElement@101..102
-- CHECK-NEXT: SimpleName@101..102
-- CHECK-NEXT: Identifier@101..102 v
-- CHECK-NEXT: RightParen@102..103 )
-- CHECK-NEXT: Severity@104..112 severity
-- CHECK-NEXT: SimpleName@113..117
-- CHECK-NEXT: Identifier@113..117 note
-- CHECK-NEXT: Semicolon@117..118 ;
-- CHECK-NEXT: WaitStatement@123..128
-- CHECK-NEXT: Wait@123..127 wait
-- CHECK-NEXT: Semicolon@127..128 ;
