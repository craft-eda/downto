architecture a of e is
begin
  mon: postponed process (s) is
  begin
    report "s changed";
  end postponed process mon;
  postponed process begin wait; end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..166
-- CHECK-NEXT: ProcessStatement@31..121
-- CHECK-NEXT: Label@31..35
-- CHECK-NEXT: DefiningName@31..34
-- CHECK-NEXT: Identifier@31..34 mon
-- CHECK-NEXT: Colon@34..35 :
-- CHECK-NEXT: Postponed@36..45 postponed
-- CHECK-NEXT: Process@46..53 process
-- CHECK-NEXT: LeftParen@54..55 (
-- CHECK-NEXT: SensitivityList@55..56
-- CHECK-NEXT: SimpleName@55..56
-- CHECK-NEXT: Identifier@55..56 s
-- CHECK-NEXT: RightParen@56..57 )
-- CHECK-NEXT: Is@58..60 is
-- CHECK-NEXT: DeclarativePart@63..63
-- CHECK-NEXT: Begin@63..68 begin
-- CHECK-NEXT: SequentialStatements@73..92
-- CHECK-NEXT: ReportStatement@73..92
-- CHECK-NEXT: Report@73..79 report
-- CHECK-NEXT: Literal@80..91
-- CHECK-NEXT: StringLiteral@80..91 "s changed"
-- CHECK-NEXT: Semicolon@91..92 ;
-- CHECK-NEXT: End@95..98 end
-- CHECK-NEXT: Postponed@99..108 postponed
-- CHECK-NEXT: Process@109..116 process
-- CHECK-NEXT: ClosingName@117..120
-- CHECK-NEXT: Identifier@117..120 mon
-- CHECK-NEXT: Semicolon@120..121 ;
-- CHECK-NEXT: ProcessStatement@124..166
-- CHECK-NEXT: Postponed@124..133 postponed
-- CHECK-NEXT: Process@134..141 process
-- CHECK-NEXT: DeclarativePart@142..142
-- CHECK-NEXT: Begin@142..147 begin
-- CHECK-NEXT: SequentialStatements@148..153
-- CHECK-NEXT: WaitStatement@148..153
-- CHECK-NEXT: Wait@148..152 wait
-- CHECK-NEXT: Semicolon@152..153 ;
-- CHECK-NEXT: End@154..157 end
-- CHECK-NEXT: Process@158..165 process
-- CHECK-NEXT: Semicolon@165..166 ;
