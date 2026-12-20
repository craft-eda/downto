configuration c of top is
  for rtl
    for gen(0)
    end for;
    for gen(1 to 3)
    end for;
    for alt_gen(fast)
    end for;
    for blk
    end for;
  end for;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockConfiguration@28..167
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: BlockConfiguration@40..63
-- CHECK-NEXT: For@40..43 for
-- CHECK-NEXT: BlockSpecification@44..50
-- CHECK-NEXT: SimpleName@44..47
-- CHECK-NEXT: Identifier@44..47 gen
-- CHECK-NEXT: LeftParen@47..48 (
-- CHECK-NEXT: Literal@48..49
-- CHECK-NEXT: DecimalLiteral@48..49 0
-- CHECK-NEXT: RightParen@49..50 )
-- CHECK-NEXT: End@55..58 end
-- CHECK-NEXT: For@59..62 for
-- CHECK-NEXT: Semicolon@62..63 ;
-- CHECK-NEXT: BlockConfiguration@68..96
-- CHECK-NEXT: For@68..71 for
-- CHECK-NEXT: BlockSpecification@72..83
-- CHECK-NEXT: SimpleName@72..75
-- CHECK-NEXT: Identifier@72..75 gen
-- CHECK-NEXT: LeftParen@75..76 (
-- CHECK-NEXT: RangeExpr@76..82
-- CHECK-NEXT: Literal@76..77
-- CHECK-NEXT: DecimalLiteral@76..77 1
-- CHECK-NEXT: To@78..80 to
-- CHECK-NEXT: Literal@81..82
-- CHECK-NEXT: DecimalLiteral@81..82 3
-- CHECK-NEXT: RightParen@82..83 )
-- CHECK-NEXT: End@88..91 end
-- CHECK-NEXT: For@92..95 for
-- CHECK-NEXT: Semicolon@95..96 ;
-- CHECK-NEXT: BlockConfiguration@101..131
-- CHECK-NEXT: For@101..104 for
-- CHECK-NEXT: BlockSpecification@105..118
-- CHECK-NEXT: SimpleName@105..112
-- CHECK-NEXT: Identifier@105..112 alt_gen
-- CHECK-NEXT: LeftParen@112..113 (
-- CHECK-NEXT: SimpleName@113..117
-- CHECK-NEXT: Identifier@113..117 fast
-- CHECK-NEXT: RightParen@117..118 )
-- CHECK-NEXT: End@123..126 end
-- CHECK-NEXT: For@127..130 for
-- CHECK-NEXT: Semicolon@130..131 ;
-- CHECK-NEXT: BlockConfiguration@136..156
-- CHECK-NEXT: For@136..139 for
-- CHECK-NEXT: BlockSpecification@140..143
-- CHECK-NEXT: SimpleName@140..143
-- CHECK-NEXT: Identifier@140..143 blk
-- CHECK-NEXT: End@148..151 end
-- CHECK-NEXT: For@152..155 for
-- CHECK-NEXT: Semicolon@155..156 ;
-- CHECK-NEXT: End@159..162 end
-- CHECK-NEXT: For@163..166 for
-- CHECK-NEXT: Semicolon@166..167 ;
