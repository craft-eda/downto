architecture rtl of e is
begin
  g1 : if a1: w > 8 generate
    signal z : bit;
  begin
  end a1;
  elsif a2: w > 4 generate
  else generate
  end;
  end generate g1;
  g2 : case w generate
    when 8 => assert true;
    when others => end;
  end generate;
end rtl;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@33..256
-- CHECK-NEXT: IfGenerate@33..166
-- CHECK-NEXT: Label@33..37
-- CHECK-NEXT: DefiningName@33..35
-- CHECK-NEXT: Identifier@33..35 g1
-- CHECK-NEXT: Colon@36..37 :
-- CHECK-NEXT: IfGenerateBranch@38..97
-- CHECK-NEXT: If@38..40 if
-- CHECK-NEXT: Label@41..44
-- CHECK-NEXT: DefiningName@41..43
-- CHECK-NEXT: Identifier@41..43 a1
-- CHECK-NEXT: Colon@43..44 :
-- CHECK-NEXT: BinaryExpr@45..50
-- CHECK-NEXT: SimpleName@45..46
-- CHECK-NEXT: Identifier@45..46 w
-- CHECK-NEXT: Greater@47..48 >
-- CHECK-NEXT: Literal@49..50
-- CHECK-NEXT: DecimalLiteral@49..50 8
-- CHECK-NEXT: Generate@51..59 generate
-- CHECK-NEXT: GenerateStatementBody@64..97
-- CHECK-NEXT: DeclarativePart@64..79
-- CHECK-NEXT: SignalDeclaration@64..79
-- CHECK-NEXT: Signal@64..70 signal
-- CHECK-NEXT: IdentifierList@71..72
-- CHECK-NEXT: DefiningName@71..72
-- CHECK-NEXT: Identifier@71..72 z
-- CHECK-NEXT: Colon@73..74 :
-- CHECK-NEXT: SubtypeIndication@75..78
-- CHECK-NEXT: SimpleName@75..78
-- CHECK-NEXT: Identifier@75..78 bit
-- CHECK-NEXT: Semicolon@78..79 ;
-- CHECK-NEXT: Begin@82..87 begin
-- CHECK-NEXT: ConcurrentStatements@90..90
-- CHECK-NEXT: End@90..93 end
-- CHECK-NEXT: ClosingName@94..96
-- CHECK-NEXT: Identifier@94..96 a1
-- CHECK-NEXT: Semicolon@96..97 ;
-- CHECK-NEXT: IfGenerateBranch@100..127
-- CHECK-NEXT: Elsif@100..105 elsif
-- CHECK-NEXT: Label@106..109
-- CHECK-NEXT: DefiningName@106..108
-- CHECK-NEXT: Identifier@106..108 a2
-- CHECK-NEXT: Colon@108..109 :
-- CHECK-NEXT: BinaryExpr@110..115
-- CHECK-NEXT: SimpleName@110..111
-- CHECK-NEXT: Identifier@110..111 w
-- CHECK-NEXT: Greater@112..113 >
-- CHECK-NEXT: Literal@114..115
-- CHECK-NEXT: DecimalLiteral@114..115 4
-- CHECK-NEXT: Generate@116..124 generate
-- CHECK-NEXT: GenerateStatementBody@127..127
-- CHECK-NEXT: ConcurrentStatements@127..127
-- CHECK-NEXT: IfGenerateBranch@127..147
-- CHECK-NEXT: Else@127..131 else
-- CHECK-NEXT: Generate@132..140 generate
-- CHECK-NEXT: GenerateStatementBody@143..147
-- CHECK-NEXT: ConcurrentStatements@143..143
-- CHECK-NEXT: End@143..146 end
-- CHECK-NEXT: Semicolon@146..147 ;
-- CHECK-NEXT: End@150..153 end
-- CHECK-NEXT: Generate@154..162 generate
-- CHECK-NEXT: ClosingName@163..165
-- CHECK-NEXT: Identifier@163..165 g1
-- CHECK-NEXT: Semicolon@165..166 ;
-- CHECK-NEXT: CaseGenerate@169..256
-- CHECK-NEXT: Label@169..173
-- CHECK-NEXT: DefiningName@169..171
-- CHECK-NEXT: Identifier@169..171 g2
-- CHECK-NEXT: Colon@172..173 :
-- CHECK-NEXT: Case@174..178 case
-- CHECK-NEXT: SimpleName@179..180
-- CHECK-NEXT: Identifier@179..180 w
-- CHECK-NEXT: Generate@181..189 generate
-- CHECK-NEXT: CaseGenerateAlternative@194..216
-- CHECK-NEXT: When@194..198 when
-- CHECK-NEXT: Choices@199..200
-- CHECK-NEXT: Literal@199..200
-- CHECK-NEXT: DecimalLiteral@199..200 8
-- CHECK-NEXT: Arrow@201..203 =>
-- CHECK-NEXT: GenerateStatementBody@204..216
-- CHECK-NEXT: ConcurrentStatements@204..216
-- CHECK-NEXT: ConcurrentAssertion@204..216
-- CHECK-NEXT: Assert@204..210 assert
-- CHECK-NEXT: SimpleName@211..215
-- CHECK-NEXT: Identifier@211..215 true
-- CHECK-NEXT: Semicolon@215..216 ;
-- CHECK-NEXT: CaseGenerateAlternative@221..240
-- CHECK-NEXT: When@221..225 when
-- CHECK-NEXT: Choices@226..232
-- CHECK-NEXT: Others@226..232 others
-- CHECK-NEXT: Arrow@233..235 =>
-- CHECK-NEXT: GenerateStatementBody@236..240
-- CHECK-NEXT: ConcurrentStatements@236..236
-- CHECK-NEXT: End@236..239 end
-- CHECK-NEXT: Semicolon@239..240 ;
-- CHECK-NEXT: End@243..246 end
-- CHECK-NEXT: Generate@247..255 generate
-- CHECK-NEXT: Semicolon@255..256 ;
