architecture a of e is
begin
  for i in 0 to 3 generate
  end generate;
  if c generate end generate;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..101
-- CHECK-NEXT: ForGenerate@31..71
-- CHECK-NEXT: For@31..34 for
-- CHECK-NEXT: ParameterSpecification@35..46
-- CHECK-NEXT: DefiningName@35..36
-- CHECK-NEXT: Identifier@35..36 i
-- CHECK-NEXT: In@37..39 in
-- CHECK-NEXT: RangeExpr@40..46
-- CHECK-NEXT: Literal@40..41
-- CHECK-NEXT: DecimalLiteral@40..41 0
-- CHECK-NEXT: To@42..44 to
-- CHECK-NEXT: Literal@45..46
-- CHECK-NEXT: DecimalLiteral@45..46 3
-- CHECK-NEXT: Generate@47..55 generate
-- CHECK-NEXT: GenerateStatementBody@58..58
-- CHECK-NEXT: ConcurrentStatements@58..58
-- CHECK-NEXT: End@58..61 end
-- CHECK-NEXT: Generate@62..70 generate
-- CHECK-NEXT: Semicolon@70..71 ;
-- CHECK-NEXT: IfGenerate@74..101
-- CHECK-NEXT: IfGenerateBranch@74..88
-- CHECK-NEXT: If@74..76 if
-- CHECK-NEXT: SimpleName@77..78
-- CHECK-NEXT: Identifier@77..78 c
-- CHECK-NEXT: Generate@79..87 generate
-- CHECK-NEXT: GenerateStatementBody@88..88
-- CHECK-NEXT: ConcurrentStatements@88..88
-- CHECK-NEXT: End@88..91 end
-- CHECK-NEXT: Generate@92..100 generate
-- CHECK-NEXT: Semicolon@100..101 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..34: error[DT0101]: this statement requires a label
-- CHECK: input.vhd:74..76: error[DT0101]: this statement requires a label
-- CHECK-NOT: error[
