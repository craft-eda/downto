configuration c of top is
  for rtl
    for u1 : sub
      use entity work.sub;
      for structural
        for leaf_gen(0)
          for all : cell use entity work.cell(rtl); end for;
        end for;
      end for;
    end for;
  end for;
end configuration;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockConfiguration@28..241
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: ComponentConfiguration@40..230
-- CHECK-NEXT: For@40..43 for
-- CHECK-NEXT: ComponentSpecification@44..52
-- CHECK-NEXT: InstantiationList@44..46
-- CHECK-NEXT: SimpleName@44..46
-- CHECK-NEXT: Identifier@44..46 u1
-- CHECK-NEXT: Colon@47..48 :
-- CHECK-NEXT: SimpleName@49..52
-- CHECK-NEXT: Identifier@49..52 sub
-- CHECK-NEXT: BindingIndication@59..78
-- CHECK-NEXT: Use@59..62 use
-- CHECK-NEXT: EntityAspect@63..78
-- CHECK-NEXT: Entity@63..69 entity
-- CHECK-NEXT: SelectedName@70..78
-- CHECK-NEXT: SimpleName@70..74
-- CHECK-NEXT: Identifier@70..74 work
-- CHECK-NEXT: Dot@74..75 .
-- CHECK-NEXT: Identifier@75..78 sub
-- CHECK-NEXT: Semicolon@78..79 ;
-- CHECK-NEXT: BlockConfiguration@86..217
-- CHECK-NEXT: For@86..89 for
-- CHECK-NEXT: BlockSpecification@90..100
-- CHECK-NEXT: SimpleName@90..100
-- CHECK-NEXT: Identifier@90..100 structural
-- CHECK-NEXT: BlockConfiguration@109..202
-- CHECK-NEXT: For@109..112 for
-- CHECK-NEXT: BlockSpecification@113..124
-- CHECK-NEXT: SimpleName@113..121
-- CHECK-NEXT: Identifier@113..121 leaf_gen
-- CHECK-NEXT: LeftParen@121..122 (
-- CHECK-NEXT: Literal@122..123
-- CHECK-NEXT: DecimalLiteral@122..123 0
-- CHECK-NEXT: RightParen@123..124 )
-- CHECK-NEXT: ComponentConfiguration@135..185
-- CHECK-NEXT: For@135..138 for
-- CHECK-NEXT: ComponentSpecification@139..149
-- CHECK-NEXT: InstantiationList@139..142
-- CHECK-NEXT: All@139..142 all
-- CHECK-NEXT: Colon@143..144 :
-- CHECK-NEXT: SimpleName@145..149
-- CHECK-NEXT: Identifier@145..149 cell
-- CHECK-NEXT: BindingIndication@150..175
-- CHECK-NEXT: Use@150..153 use
-- CHECK-NEXT: EntityAspect@154..175
-- CHECK-NEXT: Entity@154..160 entity
-- CHECK-NEXT: SelectedName@161..170
-- CHECK-NEXT: SimpleName@161..165
-- CHECK-NEXT: Identifier@161..165 work
-- CHECK-NEXT: Dot@165..166 .
-- CHECK-NEXT: Identifier@166..170 cell
-- CHECK-NEXT: LeftParen@170..171 (
-- CHECK-NEXT: SimpleName@171..174
-- CHECK-NEXT: Identifier@171..174 rtl
-- CHECK-NEXT: RightParen@174..175 )
-- CHECK-NEXT: Semicolon@175..176 ;
-- CHECK-NEXT: End@177..180 end
-- CHECK-NEXT: For@181..184 for
-- CHECK-NEXT: Semicolon@184..185 ;
-- CHECK-NEXT: End@194..197 end
-- CHECK-NEXT: For@198..201 for
-- CHECK-NEXT: Semicolon@201..202 ;
-- CHECK-NEXT: End@209..212 end
-- CHECK-NEXT: For@213..216 for
-- CHECK-NEXT: Semicolon@216..217 ;
-- CHECK-NEXT: End@222..225 end
-- CHECK-NEXT: For@226..229 for
-- CHECK-NEXT: Semicolon@229..230 ;
-- CHECK-NEXT: End@233..236 end
-- CHECK-NEXT: For@237..240 for
-- CHECK-NEXT: Semicolon@240..241 ;
