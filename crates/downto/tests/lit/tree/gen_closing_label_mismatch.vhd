architecture a of e is
begin
  g1: for i in 0 to 3 generate
  end generate g2;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ForGenerate@31..78
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 g1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: For@35..38 for
-- CHECK-NEXT: ParameterSpecification@39..50
-- CHECK-NEXT: DefiningName@39..40
-- CHECK-NEXT: Identifier@39..40 i
-- CHECK-NEXT: In@41..43 in
-- CHECK-NEXT: RangeExpr@44..50
-- CHECK-NEXT: Literal@44..45
-- CHECK-NEXT: DecimalLiteral@44..45 0
-- CHECK-NEXT: To@46..48 to
-- CHECK-NEXT: Literal@49..50
-- CHECK-NEXT: DecimalLiteral@49..50 3
-- CHECK-NEXT: Generate@51..59 generate
-- CHECK-NEXT: GenerateStatementBody@62..62
-- CHECK-NEXT: ConcurrentStatements@62..62
-- CHECK-NEXT: End@62..65 end
-- CHECK-NEXT: Generate@66..74 generate
-- CHECK-NEXT: ClosingName@75..77
-- CHECK-NEXT: Identifier@75..77 g2
-- CHECK-NEXT: Semicolon@77..78 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:75..77: error[DT0102]: closing label differs from the statement label
-- CHECK-NOT: error[
