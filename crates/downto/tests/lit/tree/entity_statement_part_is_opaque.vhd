entity e is
  constant k : integer := 1;
begin
  assert k > 0 report "bad";
  p : process is begin wait; end process;
end e;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: DeclarativePart@14..40
-- CHECK-NEXT: ConstantDeclaration@14..40
-- CHECK: OpaqueStatements@49..117
-- CHECK-NEXT: Assert@49..55 assert
-- CHECK-NEXT: Identifier@56..57 k
-- CHECK-NEXT: Greater@58..59 >
-- CHECK-NEXT: DecimalLiteral@60..61 0
-- CHECK-NEXT: Report@62..68 report
-- CHECK-NEXT: StringLiteral@69..74 "bad"
-- CHECK-NEXT: Semicolon@74..75 ;
-- CHECK-NEXT: Identifier@78..79 p
-- CHECK-NEXT: Colon@80..81 :
-- CHECK-NEXT: Process@82..89 process
-- CHECK-NEXT: Is@90..92 is
-- CHECK-NEXT: Begin@93..98 begin
-- CHECK-NEXT: Wait@99..103 wait
-- CHECK-NEXT: Semicolon@103..104 ;
-- CHECK-NEXT: End@105..108 end
-- CHECK-NEXT: Process@109..116 process
-- CHECK-NEXT: Semicolon@116..117 ;
-- CHECK: ClosingName@122..123
-- CHECK-NEXT: Identifier@122..123 e
-- CHECK-NOT: error[
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
