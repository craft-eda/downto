entity e is end;
architecture a of e is
  signal s, x : bit;
begin
  g: for i in 0 to 1 generate
    s <= x;
  end; end x; end; end generate;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ForGenerate@69..141
-- CHECK-NEXT: Label@69..71
-- CHECK-NEXT: DefiningName@69..70
-- CHECK-NEXT: Identifier@69..70 g
-- CHECK-NEXT: Colon@70..71 :
-- CHECK-NEXT: For@72..75 for
-- CHECK-NEXT: ParameterSpecification@76..87
-- CHECK-NEXT: DefiningName@76..77
-- CHECK-NEXT: Identifier@76..77 i
-- CHECK-NEXT: In@78..80 in
-- CHECK-NEXT: RangeExpr@81..87
-- CHECK-NEXT: Literal@81..82
-- CHECK-NEXT: DecimalLiteral@81..82 0
-- CHECK-NEXT: To@83..85 to
-- CHECK-NEXT: Literal@86..87
-- CHECK-NEXT: DecimalLiteral@86..87 1
-- CHECK-NEXT: Generate@88..96 generate
-- CHECK-NEXT: GenerateStatementBody@101..127
-- CHECK-NEXT: ConcurrentStatements@101..108
-- CHECK-NEXT: ConcurrentSimpleSignalAssignment@101..108
-- CHECK-NEXT: SimpleName@101..102
-- CHECK-NEXT: Identifier@101..102 s
-- CHECK-NEXT: LessEqual@103..105 <=
-- CHECK-NEXT: Waveform@106..107
-- CHECK-NEXT: WaveformElement@106..107
-- CHECK-NEXT: SimpleName@106..107
-- CHECK-NEXT: Identifier@106..107 x
-- CHECK-NEXT: Semicolon@107..108 ;
-- CHECK-NEXT: End@111..114 end
-- CHECK-NEXT: Semicolon@114..115 ;
-- CHECK-NEXT: Error@116..127
-- CHECK-NEXT: End@116..119 end
-- CHECK-NEXT: Identifier@120..121 x
-- CHECK-NEXT: Semicolon@121..122 ;
-- CHECK-NEXT: End@123..126 end
-- CHECK-NEXT: Semicolon@126..127 ;
-- CHECK-NEXT: End@128..131 end
-- CHECK-NEXT: Generate@132..140 generate
-- CHECK-NEXT: Semicolon@140..141 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:116..119: error[DT0101]: 'end' closes no open statement
-- CHECK-NOT: error[
