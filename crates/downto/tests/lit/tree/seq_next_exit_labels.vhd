architecture a of e is
begin
  process begin
    rows: for r in 0 to 3 loop
      cols: for c in 0 to 3 loop
        next cols when c = r;
        next;
        exit rows when m(r, c) = 0;
        exit;
      end loop cols;
    end loop rows;
    wait;
  end process;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: SequentialStatements@49..252
-- CHECK-NEXT: LoopStatement@49..242
-- CHECK-NEXT: Label@49..54
-- CHECK-NEXT: DefiningName@49..53
-- CHECK-NEXT: Identifier@49..53 rows
-- CHECK-NEXT: Colon@53..54 :
-- CHECK-NEXT: IterationScheme@55..70
-- CHECK-NEXT: For@55..58 for
-- CHECK-NEXT: ParameterSpecification@59..70
-- CHECK-NEXT: DefiningName@59..60
-- CHECK-NEXT: Identifier@59..60 r
-- CHECK-NEXT: In@61..63 in
-- CHECK-NEXT: RangeExpr@64..70
-- CHECK-NEXT: Literal@64..65
-- CHECK-NEXT: DecimalLiteral@64..65 0
-- CHECK-NEXT: To@66..68 to
-- CHECK-NEXT: Literal@69..70
-- CHECK-NEXT: DecimalLiteral@69..70 3
-- CHECK-NEXT: Loop@71..75 loop
-- CHECK-NEXT: SequentialStatements@82..223
-- CHECK-NEXT: LoopStatement@82..223
-- CHECK-NEXT: Label@82..87
-- CHECK-NEXT: DefiningName@82..86
-- CHECK-NEXT: Identifier@82..86 cols
-- CHECK-NEXT: Colon@86..87 :
-- CHECK-NEXT: IterationScheme@88..103
-- CHECK-NEXT: For@88..91 for
-- CHECK-NEXT: ParameterSpecification@92..103
-- CHECK-NEXT: DefiningName@92..93
-- CHECK-NEXT: Identifier@92..93 c
-- CHECK-NEXT: In@94..96 in
-- CHECK-NEXT: RangeExpr@97..103
-- CHECK-NEXT: Literal@97..98
-- CHECK-NEXT: DecimalLiteral@97..98 0
-- CHECK-NEXT: To@99..101 to
-- CHECK-NEXT: Literal@102..103
-- CHECK-NEXT: DecimalLiteral@102..103 3
-- CHECK-NEXT: Loop@104..108 loop
-- CHECK-NEXT: SequentialStatements@117..202
-- CHECK-NEXT: NextStatement@117..138
-- CHECK-NEXT: Next@117..121 next
-- CHECK-NEXT: SimpleName@122..126
-- CHECK-NEXT: Identifier@122..126 cols
-- CHECK-NEXT: When@127..131 when
-- CHECK-NEXT: BinaryExpr@132..137
-- CHECK-NEXT: SimpleName@132..133
-- CHECK-NEXT: Identifier@132..133 c
-- CHECK-NEXT: Equal@134..135 =
-- CHECK-NEXT: SimpleName@136..137
-- CHECK-NEXT: Identifier@136..137 r
-- CHECK-NEXT: Semicolon@137..138 ;
-- CHECK-NEXT: NextStatement@147..152
-- CHECK-NEXT: Next@147..151 next
-- CHECK-NEXT: Semicolon@151..152 ;
-- CHECK-NEXT: ExitStatement@161..188
-- CHECK-NEXT: Exit@161..165 exit
-- CHECK-NEXT: SimpleName@166..170
-- CHECK-NEXT: Identifier@166..170 rows
-- CHECK-NEXT: When@171..175 when
-- CHECK-NEXT: BinaryExpr@176..187
-- CHECK-NEXT: Application@176..183
-- CHECK-NEXT: SimpleName@176..177
-- CHECK-NEXT: Identifier@176..177 m
-- CHECK-NEXT: AssociationList@177..183
-- CHECK-NEXT: LeftParen@177..178 (
-- CHECK-NEXT: AssociationElement@178..179
-- CHECK-NEXT: SimpleName@178..179
-- CHECK-NEXT: Identifier@178..179 r
-- CHECK-NEXT: Comma@179..180 ,
-- CHECK-NEXT: AssociationElement@181..182
-- CHECK-NEXT: SimpleName@181..182
-- CHECK-NEXT: Identifier@181..182 c
-- CHECK-NEXT: RightParen@182..183 )
-- CHECK-NEXT: Equal@184..185 =
-- CHECK-NEXT: Literal@186..187
-- CHECK-NEXT: DecimalLiteral@186..187 0
-- CHECK-NEXT: Semicolon@187..188 ;
-- CHECK-NEXT: ExitStatement@197..202
-- CHECK-NEXT: Exit@197..201 exit
-- CHECK-NEXT: Semicolon@201..202 ;
-- CHECK-NEXT: End@209..212 end
-- CHECK-NEXT: Loop@213..217 loop
-- CHECK-NEXT: ClosingName@218..222
-- CHECK-NEXT: Identifier@218..222 cols
-- CHECK-NEXT: Semicolon@222..223 ;
-- CHECK-NEXT: End@228..231 end
-- CHECK-NEXT: Loop@232..236 loop
-- CHECK-NEXT: ClosingName@237..241
-- CHECK-NEXT: Identifier@237..241 rows
-- CHECK-NEXT: Semicolon@241..242 ;
-- CHECK-NEXT: WaitStatement@247..252
-- CHECK-NEXT: Wait@247..251 wait
-- CHECK-NEXT: Semicolon@251..252 ;
