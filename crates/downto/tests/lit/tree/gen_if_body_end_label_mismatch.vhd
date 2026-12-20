architecture a of e is
begin
  g: if one: c generate
  end two;
  end generate;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: IfGenerate@31..79
-- CHECK-NEXT: Label@31..33
-- CHECK-NEXT: DefiningName@31..32
-- CHECK-NEXT: Identifier@31..32 g
-- CHECK-NEXT: Colon@32..33 :
-- CHECK-NEXT: IfGenerateBranch@34..63
-- CHECK-NEXT: If@34..36 if
-- CHECK-NEXT: Label@37..41
-- CHECK-NEXT: DefiningName@37..40
-- CHECK-NEXT: Identifier@37..40 one
-- CHECK-NEXT: Colon@40..41 :
-- CHECK-NEXT: SimpleName@42..43
-- CHECK-NEXT: Identifier@42..43 c
-- CHECK-NEXT: Generate@44..52 generate
-- CHECK-NEXT: GenerateStatementBody@55..63
-- CHECK-NEXT: ConcurrentStatements@55..55
-- CHECK-NEXT: End@55..58 end
-- CHECK-NEXT: ClosingName@59..62
-- CHECK-NEXT: Identifier@59..62 two
-- CHECK-NEXT: Semicolon@62..63 ;
-- CHECK-NEXT: End@66..69 end
-- CHECK-NEXT: Generate@70..78 generate
-- CHECK-NEXT: Semicolon@78..79 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:59..62: error[DT0102]: closing label differs from the statement label
-- CHECK-NOT: error[
