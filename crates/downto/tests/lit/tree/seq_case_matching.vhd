architecture a of e is
begin
  process begin
    sel: case? code is
      when "1--" => x := 1;
      when "01-" => x := 2;
      when others => x := 0;
    end case? sel;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..181
-- CHECK-NEXT: CaseStatement@49..171
-- CHECK-NEXT: Label@49..53
-- CHECK-NEXT: DefiningName@49..52
-- CHECK-NEXT: Identifier@49..52 sel
-- CHECK-NEXT: Colon@52..53 :
-- CHECK-NEXT: Case@54..58 case
-- CHECK-NEXT: Question@58..59 ?
-- CHECK-NEXT: SimpleName@60..64
-- CHECK-NEXT: Identifier@60..64 code
-- CHECK-NEXT: Is@65..67 is
-- CHECK-NEXT: CaseStatementAlternative@74..95
-- CHECK-NEXT: When@74..78 when
-- CHECK-NEXT: Choices@79..84
-- CHECK-NEXT: Literal@79..84
-- CHECK-NEXT: StringLiteral@79..84 "1--"
-- CHECK-NEXT: Arrow@85..87 =>
-- CHECK-NEXT: SequentialStatements@88..95
-- CHECK-NEXT: SimpleVariableAssignment@88..95
-- CHECK-NEXT: SimpleName@88..89
-- CHECK-NEXT: Identifier@88..89 x
-- CHECK-NEXT: Assign@90..92 :=
-- CHECK-NEXT: Literal@93..94
-- CHECK-NEXT: DecimalLiteral@93..94 1
-- CHECK-NEXT: Semicolon@94..95 ;
-- CHECK-NEXT: CaseStatementAlternative@102..123
-- CHECK-NEXT: When@102..106 when
-- CHECK-NEXT: Choices@107..112
-- CHECK-NEXT: Literal@107..112
-- CHECK-NEXT: StringLiteral@107..112 "01-"
-- CHECK-NEXT: Arrow@113..115 =>
-- CHECK-NEXT: SequentialStatements@116..123
-- CHECK-NEXT: SimpleVariableAssignment@116..123
-- CHECK-NEXT: SimpleName@116..117
-- CHECK-NEXT: Identifier@116..117 x
-- CHECK-NEXT: Assign@118..120 :=
-- CHECK-NEXT: Literal@121..122
-- CHECK-NEXT: DecimalLiteral@121..122 2
-- CHECK-NEXT: Semicolon@122..123 ;
-- CHECK-NEXT: CaseStatementAlternative@130..152
-- CHECK-NEXT: When@130..134 when
-- CHECK-NEXT: Choices@135..141
-- CHECK-NEXT: Others@135..141 others
-- CHECK-NEXT: Arrow@142..144 =>
-- CHECK-NEXT: SequentialStatements@145..152
-- CHECK-NEXT: SimpleVariableAssignment@145..152
-- CHECK-NEXT: SimpleName@145..146
-- CHECK-NEXT: Identifier@145..146 x
-- CHECK-NEXT: Assign@147..149 :=
-- CHECK-NEXT: Literal@150..151
-- CHECK-NEXT: DecimalLiteral@150..151 0
-- CHECK-NEXT: Semicolon@151..152 ;
-- CHECK-NEXT: End@157..160 end
-- CHECK-NEXT: Case@161..165 case
-- CHECK-NEXT: Question@165..166 ?
-- CHECK-NEXT: ClosingName@167..170
-- CHECK-NEXT: Identifier@167..170 sel
-- CHECK-NEXT: Semicolon@170..171 ;
-- CHECK-NEXT: WaitStatement@176..181
-- CHECK-NEXT: Wait@176..180 wait
-- CHECK-NEXT: Semicolon@180..181 ;
