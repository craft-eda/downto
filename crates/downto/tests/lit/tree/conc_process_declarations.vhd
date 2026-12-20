architecture a of e is
begin
  process (clk)
    variable count : natural := 0;
    constant max : natural := 9;
    type state_t is (idle, run);
    file log : text;
    alias c is count;
    function next_of(n : natural) return natural is
    begin
      return (n + 1) mod max;
    end function;
    use work.util.all;
  begin
    count := next_of(count);
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..373
-- CHECK-NEXT: ProcessStatement@31..373
-- CHECK-NEXT: Process@31..38 process
-- CHECK-NEXT: LeftParen@39..40 (
-- CHECK-NEXT: SensitivityList@40..43
-- CHECK-NEXT: SimpleName@40..43
-- CHECK-NEXT: Identifier@40..43 clk
-- CHECK-NEXT: RightParen@43..44 )
-- CHECK-NEXT: DeclarativePart@49..321
-- CHECK-NEXT: VariableDeclaration@49..79
-- CHECK-NEXT: Variable@49..57 variable
-- CHECK-NEXT: IdentifierList@58..63
-- CHECK-NEXT: DefiningName@58..63
-- CHECK-NEXT: Identifier@58..63 count
-- CHECK-NEXT: Colon@64..65 :
-- CHECK-NEXT: SubtypeIndication@66..73
-- CHECK-NEXT: SimpleName@66..73
-- CHECK-NEXT: Identifier@66..73 natural
-- CHECK-NEXT: Assign@74..76 :=
-- CHECK-NEXT: Literal@77..78
-- CHECK-NEXT: DecimalLiteral@77..78 0
-- CHECK-NEXT: Semicolon@78..79 ;
-- CHECK-NEXT: ConstantDeclaration@84..112
-- CHECK-NEXT: Constant@84..92 constant
-- CHECK-NEXT: IdentifierList@93..96
-- CHECK-NEXT: DefiningName@93..96
-- CHECK-NEXT: Identifier@93..96 max
-- CHECK-NEXT: Colon@97..98 :
-- CHECK-NEXT: SubtypeIndication@99..106
-- CHECK-NEXT: SimpleName@99..106
-- CHECK-NEXT: Identifier@99..106 natural
-- CHECK-NEXT: Assign@107..109 :=
-- CHECK-NEXT: Literal@110..111
-- CHECK-NEXT: DecimalLiteral@110..111 9
-- CHECK-NEXT: Semicolon@111..112 ;
-- CHECK-NEXT: TypeDeclaration@117..145
-- CHECK-NEXT: Type@117..121 type
-- CHECK-NEXT: DefiningName@122..129
-- CHECK-NEXT: Identifier@122..129 state_t
-- CHECK-NEXT: Is@130..132 is
-- CHECK-NEXT: EnumerationTypeDefinition@133..144
-- CHECK-NEXT: LeftParen@133..134 (
-- CHECK-NEXT: DefiningName@134..138
-- CHECK-NEXT: Identifier@134..138 idle
-- CHECK-NEXT: Comma@138..139 ,
-- CHECK-NEXT: DefiningName@140..143
-- CHECK-NEXT: Identifier@140..143 run
-- CHECK-NEXT: RightParen@143..144 )
-- CHECK-NEXT: Semicolon@144..145 ;
-- CHECK-NEXT: FileDeclaration@150..166
-- CHECK-NEXT: File@150..154 file
-- CHECK-NEXT: IdentifierList@155..158
-- CHECK-NEXT: DefiningName@155..158
-- CHECK-NEXT: Identifier@155..158 log
-- CHECK-NEXT: Colon@159..160 :
-- CHECK-NEXT: SubtypeIndication@161..165
-- CHECK-NEXT: SimpleName@161..165
-- CHECK-NEXT: Identifier@161..165 text
-- CHECK-NEXT: Semicolon@165..166 ;
-- CHECK-NEXT: AliasDeclaration@171..188
-- CHECK-NEXT: Alias@171..176 alias
-- CHECK-NEXT: DefiningName@177..178
-- CHECK-NEXT: Identifier@177..178 c
-- CHECK-NEXT: Is@179..181 is
-- CHECK-NEXT: SimpleName@182..187
-- CHECK-NEXT: Identifier@182..187 count
-- CHECK-NEXT: Semicolon@187..188 ;
-- CHECK-NEXT: SubprogramBody@193..298
-- CHECK-NEXT: SubprogramSpecification@193..237
-- CHECK-NEXT: Function@193..201 function
-- CHECK-NEXT: DefiningName@202..209
-- CHECK-NEXT: Identifier@202..209 next_of
-- CHECK-NEXT: ParameterList@209..222
-- CHECK-NEXT: InterfaceList@209..222
-- CHECK-NEXT: LeftParen@209..210 (
-- CHECK-NEXT: InterfaceObjectDeclaration@210..221
-- CHECK-NEXT: IdentifierList@210..211
-- CHECK-NEXT: DefiningName@210..211
-- CHECK-NEXT: Identifier@210..211 n
-- CHECK-NEXT: Colon@212..213 :
-- CHECK-NEXT: SubtypeIndication@214..221
-- CHECK-NEXT: SimpleName@214..221
-- CHECK-NEXT: Identifier@214..221 natural
-- CHECK-NEXT: RightParen@221..222 )
-- CHECK-NEXT: Return@223..229 return
-- CHECK-NEXT: SimpleName@230..237
-- CHECK-NEXT: Identifier@230..237 natural
-- CHECK-NEXT: Is@238..240 is
-- CHECK-NEXT: DeclarativePart@245..245
-- CHECK-NEXT: Begin@245..250 begin
-- CHECK-NEXT: SequentialStatements@257..280
-- CHECK-NEXT: ReturnStatement@257..280
-- CHECK-NEXT: Return@257..263 return
-- CHECK-NEXT: BinaryExpr@264..279
-- CHECK-NEXT: ParenExpr@264..271
-- CHECK-NEXT: LeftParen@264..265 (
-- CHECK-NEXT: BinaryExpr@265..270
-- CHECK-NEXT: SimpleName@265..266
-- CHECK-NEXT: Identifier@265..266 n
-- CHECK-NEXT: Plus@267..268 +
-- CHECK-NEXT: Literal@269..270
-- CHECK-NEXT: DecimalLiteral@269..270 1
-- CHECK-NEXT: RightParen@270..271 )
-- CHECK-NEXT: Mod@272..275 mod
-- CHECK-NEXT: SimpleName@276..279
-- CHECK-NEXT: Identifier@276..279 max
-- CHECK-NEXT: Semicolon@279..280 ;
-- CHECK-NEXT: End@285..288 end
-- CHECK-NEXT: Function@289..297 function
-- CHECK-NEXT: Semicolon@297..298 ;
-- CHECK-NEXT: UseClause@303..321
-- CHECK-NEXT: Use@303..306 use
-- CHECK-NEXT: SelectedName@307..320
-- CHECK-NEXT: SelectedName@307..316
-- CHECK-NEXT: SimpleName@307..311
-- CHECK-NEXT: Identifier@307..311 work
-- CHECK-NEXT: Dot@311..312 .
-- CHECK-NEXT: Identifier@312..316 util
-- CHECK-NEXT: Dot@316..317 .
-- CHECK-NEXT: All@317..320 all
-- CHECK-NEXT: Semicolon@320..321 ;
-- CHECK-NEXT: Begin@324..329 begin
-- CHECK-NEXT: SequentialStatements@334..358
-- CHECK-NEXT: SimpleVariableAssignment@334..358
-- CHECK-NEXT: SimpleName@334..339
-- CHECK-NEXT: Identifier@334..339 count
-- CHECK-NEXT: Assign@340..342 :=
-- CHECK-NEXT: Application@343..357
-- CHECK-NEXT: SimpleName@343..350
-- CHECK-NEXT: Identifier@343..350 next_of
-- CHECK-NEXT: AssociationList@350..357
-- CHECK-NEXT: LeftParen@350..351 (
-- CHECK-NEXT: AssociationElement@351..356
-- CHECK-NEXT: SimpleName@351..356
-- CHECK-NEXT: Identifier@351..356 count
-- CHECK-NEXT: RightParen@356..357 )
-- CHECK-NEXT: Semicolon@357..358 ;
-- CHECK-NEXT: End@361..364 end
-- CHECK-NEXT: Process@365..372 process
-- CHECK-NEXT: Semicolon@372..373 ;
