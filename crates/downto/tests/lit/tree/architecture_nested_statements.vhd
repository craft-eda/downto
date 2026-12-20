architecture rtl of e is
begin
  p : process (clk) is
  begin
    if a then
      case s is when others => null; end case;
    elsif b then
      for i in 0 to 3 loop null; end loop;
    end if;
  end process p;
  b : block is begin end block b;
  g : for i in 0 to 1 generate end generate;
end architecture rtl;
entity next_unit is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@33..290
-- CHECK-NEXT: ProcessStatement@33..211
-- CHECK-NEXT: Label@33..36
-- CHECK-NEXT: DefiningName@33..34
-- CHECK-NEXT: Identifier@33..34 p
-- CHECK-NEXT: Colon@35..36 :
-- CHECK-NEXT: Process@37..44 process
-- CHECK-NEXT: LeftParen@45..46 (
-- CHECK-NEXT: SensitivityList@46..49
-- CHECK-NEXT: SimpleName@46..49
-- CHECK-NEXT: Identifier@46..49 clk
-- CHECK-NEXT: RightParen@49..50 )
-- CHECK-NEXT: Is@51..53 is
-- CHECK-NEXT: DeclarativePart@56..56
-- CHECK-NEXT: Begin@56..61 begin
-- CHECK-NEXT: SequentialStatements@66..194
-- CHECK-NEXT: IfStatement@66..194
-- CHECK-NEXT: IfBranch@66..122
-- CHECK-NEXT: If@66..68 if
-- CHECK-NEXT: SimpleName@69..70
-- CHECK-NEXT: Identifier@69..70 a
-- CHECK-NEXT: Then@71..75 then
-- CHECK-NEXT: SequentialStatements@82..122
-- CHECK-NEXT: CaseStatement@82..122
-- CHECK-NEXT: Case@82..86 case
-- CHECK-NEXT: SimpleName@87..88
-- CHECK-NEXT: Identifier@87..88 s
-- CHECK-NEXT: Is@89..91 is
-- CHECK-NEXT: CaseStatementAlternative@92..112
-- CHECK-NEXT: When@92..96 when
-- CHECK-NEXT: Choices@97..103
-- CHECK-NEXT: Others@97..103 others
-- CHECK-NEXT: Arrow@104..106 =>
-- CHECK-NEXT: SequentialStatements@107..112
-- CHECK-NEXT: NullStatement@107..112
-- CHECK-NEXT: Null@107..111 null
-- CHECK-NEXT: Semicolon@111..112 ;
-- CHECK-NEXT: End@113..116 end
-- CHECK-NEXT: Case@117..121 case
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NEXT: IfBranch@127..182
-- CHECK-NEXT: Elsif@127..132 elsif
-- CHECK-NEXT: SimpleName@133..134
-- CHECK-NEXT: Identifier@133..134 b
-- CHECK-NEXT: Then@135..139 then
-- CHECK-NEXT: SequentialStatements@146..182
-- CHECK-NEXT: LoopStatement@146..182
-- CHECK-NEXT: IterationScheme@146..161
-- CHECK-NEXT: For@146..149 for
-- CHECK-NEXT: ParameterSpecification@150..161
-- CHECK-NEXT: DefiningName@150..151
-- CHECK-NEXT: Identifier@150..151 i
-- CHECK-NEXT: In@152..154 in
-- CHECK-NEXT: RangeExpr@155..161
-- CHECK-NEXT: Literal@155..156
-- CHECK-NEXT: DecimalLiteral@155..156 0
-- CHECK-NEXT: To@157..159 to
-- CHECK-NEXT: Literal@160..161
-- CHECK-NEXT: DecimalLiteral@160..161 3
-- CHECK-NEXT: Loop@162..166 loop
-- CHECK-NEXT: SequentialStatements@167..172
-- CHECK-NEXT: NullStatement@167..172
-- CHECK-NEXT: Null@167..171 null
-- CHECK-NEXT: Semicolon@171..172 ;
-- CHECK-NEXT: End@173..176 end
-- CHECK-NEXT: Loop@177..181 loop
-- CHECK-NEXT: Semicolon@181..182 ;
-- CHECK-NEXT: End@187..190 end
-- CHECK-NEXT: If@191..193 if
-- CHECK-NEXT: Semicolon@193..194 ;
-- CHECK-NEXT: End@197..200 end
-- CHECK-NEXT: Process@201..208 process
-- CHECK-NEXT: ClosingName@209..210
-- CHECK-NEXT: Identifier@209..210 p
-- CHECK-NEXT: Semicolon@210..211 ;
-- CHECK-NEXT: BlockStatement@214..245
-- CHECK-NEXT: Label@214..217
-- CHECK-NEXT: DefiningName@214..215
-- CHECK-NEXT: Identifier@214..215 b
-- CHECK-NEXT: Colon@216..217 :
-- CHECK-NEXT: Block@218..223 block
-- CHECK-NEXT: Is@224..226 is
-- CHECK-NEXT: DeclarativePart@227..227
-- CHECK-NEXT: Begin@227..232 begin
-- CHECK-NEXT: ConcurrentStatements@233..233
-- CHECK-NEXT: End@233..236 end
-- CHECK-NEXT: Block@237..242 block
-- CHECK-NEXT: ClosingName@243..244
-- CHECK-NEXT: Identifier@243..244 b
-- CHECK-NEXT: Semicolon@244..245 ;
-- CHECK-NEXT: ForGenerate@248..290
-- CHECK-NEXT: Label@248..251
-- CHECK-NEXT: DefiningName@248..249
-- CHECK-NEXT: Identifier@248..249 g
-- CHECK-NEXT: Colon@250..251 :
-- CHECK-NEXT: For@252..255 for
-- CHECK-NEXT: ParameterSpecification@256..267
-- CHECK-NEXT: DefiningName@256..257
-- CHECK-NEXT: Identifier@256..257 i
-- CHECK-NEXT: In@258..260 in
-- CHECK-NEXT: RangeExpr@261..267
-- CHECK-NEXT: Literal@261..262
-- CHECK-NEXT: DecimalLiteral@261..262 0
-- CHECK-NEXT: To@263..265 to
-- CHECK-NEXT: Literal@266..267
-- CHECK-NEXT: DecimalLiteral@266..267 1
-- CHECK-NEXT: Generate@268..276 generate
-- CHECK-NEXT: GenerateStatementBody@277..277
-- CHECK-NEXT: ConcurrentStatements@277..277
-- CHECK-NEXT: End@277..280 end
-- CHECK-NEXT: Generate@281..289 generate
-- CHECK-NEXT: Semicolon@289..290 ;
