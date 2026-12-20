entity e is
  port (clk : in bit);
begin
  assert clk = '0' or clk = '1';
  chk: postponed assert true report "ok";
  watch(clk);
  w2: monitor;
  passive: process (clk) is begin report "edge"; end process;
end entity e;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@43..206
-- CHECK-NEXT: ConcurrentAssertion@43..73
-- CHECK-NEXT: Assert@43..49 assert
-- CHECK-NEXT: BinaryExpr@50..72
-- CHECK-NEXT: BinaryExpr@50..59
-- CHECK-NEXT: SimpleName@50..53
-- CHECK-NEXT: Identifier@50..53 clk
-- CHECK-NEXT: Equal@54..55 =
-- CHECK-NEXT: Literal@56..59
-- CHECK-NEXT: CharacterLiteral@56..59 '0'
-- CHECK-NEXT: Or@60..62 or
-- CHECK-NEXT: BinaryExpr@63..72
-- CHECK-NEXT: SimpleName@63..66
-- CHECK-NEXT: Identifier@63..66 clk
-- CHECK-NEXT: Equal@67..68 =
-- CHECK-NEXT: Literal@69..72
-- CHECK-NEXT: CharacterLiteral@69..72 '1'
-- CHECK-NEXT: Semicolon@72..73 ;
-- CHECK-NEXT: ConcurrentAssertion@76..115
-- CHECK-NEXT: Label@76..80
-- CHECK-NEXT: DefiningName@76..79
-- CHECK-NEXT: Identifier@76..79 chk
-- CHECK-NEXT: Colon@79..80 :
-- CHECK-NEXT: Postponed@81..90 postponed
-- CHECK-NEXT: Assert@91..97 assert
-- CHECK-NEXT: SimpleName@98..102
-- CHECK-NEXT: Identifier@98..102 true
-- CHECK-NEXT: Report@103..109 report
-- CHECK-NEXT: Literal@110..114
-- CHECK-NEXT: StringLiteral@110..114 "ok"
-- CHECK-NEXT: Semicolon@114..115 ;
-- CHECK-NEXT: ConcurrentProcedureCall@118..129
-- CHECK-NEXT: Application@118..128
-- CHECK-NEXT: SimpleName@118..123
-- CHECK-NEXT: Identifier@118..123 watch
-- CHECK-NEXT: AssociationList@123..128
-- CHECK-NEXT: LeftParen@123..124 (
-- CHECK-NEXT: AssociationElement@124..127
-- CHECK-NEXT: SimpleName@124..127
-- CHECK-NEXT: Identifier@124..127 clk
-- CHECK-NEXT: RightParen@127..128 )
-- CHECK-NEXT: Semicolon@128..129 ;
-- CHECK-NEXT: ConcurrentProcedureCall@132..144
-- CHECK-NEXT: Label@132..135
-- CHECK-NEXT: DefiningName@132..134
-- CHECK-NEXT: Identifier@132..134 w2
-- CHECK-NEXT: Colon@134..135 :
-- CHECK-NEXT: SimpleName@136..143
-- CHECK-NEXT: Identifier@136..143 monitor
-- CHECK-NEXT: Semicolon@143..144 ;
-- CHECK-NEXT: ProcessStatement@147..206
-- CHECK-NEXT: Label@147..155
-- CHECK-NEXT: DefiningName@147..154
-- CHECK-NEXT: Identifier@147..154 passive
-- CHECK-NEXT: Colon@154..155 :
-- CHECK-NEXT: Process@156..163 process
-- CHECK-NEXT: LeftParen@164..165 (
-- CHECK-NEXT: SensitivityList@165..168
-- CHECK-NEXT: SimpleName@165..168
-- CHECK-NEXT: Identifier@165..168 clk
-- CHECK-NEXT: RightParen@168..169 )
-- CHECK-NEXT: Is@170..172 is
-- CHECK-NEXT: DeclarativePart@173..173
-- CHECK-NEXT: Begin@173..178 begin
-- CHECK-NEXT: SequentialStatements@179..193
-- CHECK-NEXT: ReportStatement@179..193
-- CHECK-NEXT: Report@179..185 report
-- CHECK-NEXT: Literal@186..192
-- CHECK-NEXT: StringLiteral@186..192 "edge"
-- CHECK-NEXT: Semicolon@192..193 ;
-- CHECK-NEXT: End@194..197 end
-- CHECK-NEXT: Process@198..205 process
-- CHECK-NEXT: Semicolon@205..206 ;
