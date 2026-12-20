architecture a of e is
begin
  process begin
    case state is
      when idle => n := 0;
      when run | hold => n := 1;
      when 3 to 5 => n := 2;
      when t'low => null;
      when others => n := 9;
    end case;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..230
-- CHECK-NEXT: CaseStatement@49..220
-- CHECK-NEXT: Case@49..53 case
-- CHECK-NEXT: SimpleName@54..59
-- CHECK-NEXT: Identifier@54..59 state
-- CHECK-NEXT: Is@60..62 is
-- CHECK-NEXT: CaseStatementAlternative@69..89
-- CHECK-NEXT: When@69..73 when
-- CHECK-NEXT: Choices@74..78
-- CHECK-NEXT: SimpleName@74..78
-- CHECK-NEXT: Identifier@74..78 idle
-- CHECK-NEXT: Arrow@79..81 =>
-- CHECK-NEXT: SequentialStatements@82..89
-- CHECK-NEXT: SimpleVariableAssignment@82..89
-- CHECK-NEXT: SimpleName@82..83
-- CHECK-NEXT: Identifier@82..83 n
-- CHECK-NEXT: Assign@84..86 :=
-- CHECK-NEXT: Literal@87..88
-- CHECK-NEXT: DecimalLiteral@87..88 0
-- CHECK-NEXT: Semicolon@88..89 ;
-- CHECK-NEXT: CaseStatementAlternative@96..122
-- CHECK-NEXT: When@96..100 when
-- CHECK-NEXT: Choices@101..111
-- CHECK-NEXT: SimpleName@101..104
-- CHECK-NEXT: Identifier@101..104 run
-- CHECK-NEXT: Bar@105..106 |
-- CHECK-NEXT: SimpleName@107..111
-- CHECK-NEXT: Identifier@107..111 hold
-- CHECK-NEXT: Arrow@112..114 =>
-- CHECK-NEXT: SequentialStatements@115..122
-- CHECK-NEXT: SimpleVariableAssignment@115..122
-- CHECK-NEXT: SimpleName@115..116
-- CHECK-NEXT: Identifier@115..116 n
-- CHECK-NEXT: Assign@117..119 :=
-- CHECK-NEXT: Literal@120..121
-- CHECK-NEXT: DecimalLiteral@120..121 1
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NEXT: CaseStatementAlternative@129..151
-- CHECK-NEXT: When@129..133 when
-- CHECK-NEXT: Choices@134..140
-- CHECK-NEXT: RangeExpr@134..140
-- CHECK-NEXT: Literal@134..135
-- CHECK-NEXT: DecimalLiteral@134..135 3
-- CHECK-NEXT: To@136..138 to
-- CHECK-NEXT: Literal@139..140
-- CHECK-NEXT: DecimalLiteral@139..140 5
-- CHECK-NEXT: Arrow@141..143 =>
-- CHECK-NEXT: SequentialStatements@144..151
-- CHECK-NEXT: SimpleVariableAssignment@144..151
-- CHECK-NEXT: SimpleName@144..145
-- CHECK-NEXT: Identifier@144..145 n
-- CHECK-NEXT: Assign@146..148 :=
-- CHECK-NEXT: Literal@149..150
-- CHECK-NEXT: DecimalLiteral@149..150 2
-- CHECK-NEXT: Semicolon@150..151 ;
-- CHECK-NEXT: CaseStatementAlternative@158..177
-- CHECK-NEXT: When@158..162 when
-- CHECK-NEXT: Choices@163..168
-- CHECK-NEXT: AttributeName@163..168
-- CHECK-NEXT: SimpleName@163..164
-- CHECK-NEXT: Identifier@163..164 t
-- CHECK-NEXT: Tick@164..165 '
-- CHECK-NEXT: Identifier@165..168 low
-- CHECK-NEXT: Arrow@169..171 =>
-- CHECK-NEXT: SequentialStatements@172..177
-- CHECK-NEXT: NullStatement@172..177
-- CHECK-NEXT: Null@172..176 null
-- CHECK-NEXT: Semicolon@176..177 ;
-- CHECK-NEXT: CaseStatementAlternative@184..206
-- CHECK-NEXT: When@184..188 when
-- CHECK-NEXT: Choices@189..195
-- CHECK-NEXT: Others@189..195 others
-- CHECK-NEXT: Arrow@196..198 =>
-- CHECK-NEXT: SequentialStatements@199..206
-- CHECK-NEXT: SimpleVariableAssignment@199..206
-- CHECK-NEXT: SimpleName@199..200
-- CHECK-NEXT: Identifier@199..200 n
-- CHECK-NEXT: Assign@201..203 :=
-- CHECK-NEXT: Literal@204..205
-- CHECK-NEXT: DecimalLiteral@204..205 9
-- CHECK-NEXT: Semicolon@205..206 ;
-- CHECK-NEXT: End@211..214 end
-- CHECK-NEXT: Case@215..219 case
-- CHECK-NEXT: Semicolon@219..220 ;
-- CHECK-NEXT: WaitStatement@225..230
-- CHECK-NEXT: Wait@225..229 wait
-- CHECK-NEXT: Semicolon@229..230 ;
