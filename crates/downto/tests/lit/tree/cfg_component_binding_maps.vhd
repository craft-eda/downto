configuration c of top is
  for rtl
    for u1 : leaf
      use entity work.leaf(rtl)
        generic map (width => 8)
        port map (a => x, b => open);
    end for;
    for u2 : leaf
      generic map (width => 4);
    end for;
  end for;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockConfiguration@28..243
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: ComponentConfiguration@40..169
-- CHECK-NEXT: For@40..43 for
-- CHECK-NEXT: ComponentSpecification@44..53
-- CHECK-NEXT: InstantiationList@44..46
-- CHECK-NEXT: SimpleName@44..46
-- CHECK-NEXT: Identifier@44..46 u1
-- CHECK-NEXT: Colon@47..48 :
-- CHECK-NEXT: SimpleName@49..53
-- CHECK-NEXT: Identifier@49..53 leaf
-- CHECK-NEXT: BindingIndication@60..155
-- CHECK-NEXT: Use@60..63 use
-- CHECK-NEXT: EntityAspect@64..85
-- CHECK-NEXT: Entity@64..70 entity
-- CHECK-NEXT: SelectedName@71..80
-- CHECK-NEXT: SimpleName@71..75
-- CHECK-NEXT: Identifier@71..75 work
-- CHECK-NEXT: Dot@75..76 .
-- CHECK-NEXT: Identifier@76..80 leaf
-- CHECK-NEXT: LeftParen@80..81 (
-- CHECK-NEXT: SimpleName@81..84
-- CHECK-NEXT: Identifier@81..84 rtl
-- CHECK-NEXT: RightParen@84..85 )
-- CHECK-NEXT: GenericMapAspect@94..118
-- CHECK-NEXT: Generic@94..101 generic
-- CHECK-NEXT: Map@102..105 map
-- CHECK-NEXT: AssociationList@106..118
-- CHECK-NEXT: LeftParen@106..107 (
-- CHECK-NEXT: AssociationElement@107..117
-- CHECK-NEXT: Formal@107..112
-- CHECK-NEXT: SimpleName@107..112
-- CHECK-NEXT: Identifier@107..112 width
-- CHECK-NEXT: Arrow@113..115 =>
-- CHECK-NEXT: Literal@116..117
-- CHECK-NEXT: DecimalLiteral@116..117 8
-- CHECK-NEXT: RightParen@117..118 )
-- CHECK-NEXT: PortMapAspect@127..155
-- CHECK-NEXT: Port@127..131 port
-- CHECK-NEXT: Map@132..135 map
-- CHECK-NEXT: AssociationList@136..155
-- CHECK-NEXT: LeftParen@136..137 (
-- CHECK-NEXT: AssociationElement@137..143
-- CHECK-NEXT: Formal@137..138
-- CHECK-NEXT: SimpleName@137..138
-- CHECK-NEXT: Identifier@137..138 a
-- CHECK-NEXT: Arrow@139..141 =>
-- CHECK-NEXT: SimpleName@142..143
-- CHECK-NEXT: Identifier@142..143 x
-- CHECK-NEXT: Comma@143..144 ,
-- CHECK-NEXT: AssociationElement@145..154
-- CHECK-NEXT: Formal@145..146
-- CHECK-NEXT: SimpleName@145..146
-- CHECK-NEXT: Identifier@145..146 b
-- CHECK-NEXT: Arrow@147..149 =>
-- CHECK-NEXT: Open@150..154 open
-- CHECK-NEXT: RightParen@154..155 )
-- CHECK-NEXT: Semicolon@155..156 ;
-- CHECK-NEXT: End@161..164 end
-- CHECK-NEXT: For@165..168 for
-- CHECK-NEXT: Semicolon@168..169 ;
-- CHECK-NEXT: ComponentConfiguration@174..232
-- CHECK-NEXT: For@174..177 for
-- CHECK-NEXT: ComponentSpecification@178..187
-- CHECK-NEXT: InstantiationList@178..180
-- CHECK-NEXT: SimpleName@178..180
-- CHECK-NEXT: Identifier@178..180 u2
-- CHECK-NEXT: Colon@181..182 :
-- CHECK-NEXT: SimpleName@183..187
-- CHECK-NEXT: Identifier@183..187 leaf
-- CHECK-NEXT: BindingIndication@194..218
-- CHECK-NEXT: GenericMapAspect@194..218
-- CHECK-NEXT: Generic@194..201 generic
-- CHECK-NEXT: Map@202..205 map
-- CHECK-NEXT: AssociationList@206..218
-- CHECK-NEXT: LeftParen@206..207 (
-- CHECK-NEXT: AssociationElement@207..217
-- CHECK-NEXT: Formal@207..212
-- CHECK-NEXT: SimpleName@207..212
-- CHECK-NEXT: Identifier@207..212 width
-- CHECK-NEXT: Arrow@213..215 =>
-- CHECK-NEXT: Literal@216..217
-- CHECK-NEXT: DecimalLiteral@216..217 4
-- CHECK-NEXT: RightParen@217..218 )
-- CHECK-NEXT: Semicolon@218..219 ;
-- CHECK-NEXT: End@224..227 end
-- CHECK-NEXT: For@228..231 for
-- CHECK-NEXT: Semicolon@231..232 ;
-- CHECK-NEXT: End@235..238 end
-- CHECK-NEXT: For@239..242 for
-- CHECK-NEXT: Semicolon@242..243 ;
