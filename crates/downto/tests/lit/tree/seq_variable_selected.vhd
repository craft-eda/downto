architecture a of e is
begin
  process
    variable v : integer;
  begin
    with op select v := x + y when add, x - y when sub, 0 when others;
    with code select? v := 1 when "1--", 2 when others;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@77..209
-- CHECK-NEXT: SelectedVariableAssignment@77..143
-- CHECK-NEXT: With@77..81 with
-- CHECK-NEXT: SimpleName@82..84
-- CHECK-NEXT: Identifier@82..84 op
-- CHECK-NEXT: Select@85..91 select
-- CHECK-NEXT: SimpleName@92..93
-- CHECK-NEXT: Identifier@92..93 v
-- CHECK-NEXT: Assign@94..96 :=
-- CHECK-NEXT: SelectedExpressions@97..142
-- CHECK-NEXT: SelectedExpression@97..111
-- CHECK-NEXT: BinaryExpr@97..102
-- CHECK-NEXT: SimpleName@97..98
-- CHECK-NEXT: Identifier@97..98 x
-- CHECK-NEXT: Plus@99..100 +
-- CHECK-NEXT: SimpleName@101..102
-- CHECK-NEXT: Identifier@101..102 y
-- CHECK-NEXT: When@103..107 when
-- CHECK-NEXT: Choices@108..111
-- CHECK-NEXT: SimpleName@108..111
-- CHECK-NEXT: Identifier@108..111 add
-- CHECK-NEXT: Comma@111..112 ,
-- CHECK-NEXT: SelectedExpression@113..127
-- CHECK-NEXT: BinaryExpr@113..118
-- CHECK-NEXT: SimpleName@113..114
-- CHECK-NEXT: Identifier@113..114 x
-- CHECK-NEXT: Minus@115..116 -
-- CHECK-NEXT: SimpleName@117..118
-- CHECK-NEXT: Identifier@117..118 y
-- CHECK-NEXT: When@119..123 when
-- CHECK-NEXT: Choices@124..127
-- CHECK-NEXT: SimpleName@124..127
-- CHECK-NEXT: Identifier@124..127 sub
-- CHECK-NEXT: Comma@127..128 ,
-- CHECK-NEXT: SelectedExpression@129..142
-- CHECK-NEXT: Literal@129..130
-- CHECK-NEXT: DecimalLiteral@129..130 0
-- CHECK-NEXT: When@131..135 when
-- CHECK-NEXT: Choices@136..142
-- CHECK-NEXT: Others@136..142 others
-- CHECK-NEXT: Semicolon@142..143 ;
-- CHECK-NEXT: SelectedVariableAssignment@148..199
-- CHECK-NEXT: With@148..152 with
-- CHECK-NEXT: SimpleName@153..157
-- CHECK-NEXT: Identifier@153..157 code
-- CHECK-NEXT: Select@158..164 select
-- CHECK-NEXT: Question@164..165 ?
-- CHECK-NEXT: SimpleName@166..167
-- CHECK-NEXT: Identifier@166..167 v
-- CHECK-NEXT: Assign@168..170 :=
-- CHECK-NEXT: SelectedExpressions@171..198
-- CHECK-NEXT: SelectedExpression@171..183
-- CHECK-NEXT: Literal@171..172
-- CHECK-NEXT: DecimalLiteral@171..172 1
-- CHECK-NEXT: When@173..177 when
-- CHECK-NEXT: Choices@178..183
-- CHECK-NEXT: Literal@178..183
-- CHECK-NEXT: StringLiteral@178..183 "1--"
-- CHECK-NEXT: Comma@183..184 ,
-- CHECK-NEXT: SelectedExpression@185..198
-- CHECK-NEXT: Literal@185..186
-- CHECK-NEXT: DecimalLiteral@185..186 2
-- CHECK-NEXT: When@187..191 when
-- CHECK-NEXT: Choices@192..198
-- CHECK-NEXT: Others@192..198 others
-- CHECK-NEXT: Semicolon@198..199 ;
-- CHECK-NEXT: WaitStatement@204..209
-- CHECK-NEXT: Wait@204..208 wait
-- CHECK-NEXT: Semicolon@208..209 ;
