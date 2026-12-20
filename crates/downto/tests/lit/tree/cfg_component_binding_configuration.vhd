configuration c of top is
  for rtl
    for u1, u2 : leaf use configuration work.leaf_cfg; end for;
  end for;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockConfiguration@28..110
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: ComponentConfiguration@40..99
-- CHECK-NEXT: For@40..43 for
-- CHECK-NEXT: ComponentSpecification@44..57
-- CHECK-NEXT: InstantiationList@44..50
-- CHECK-NEXT: SimpleName@44..46
-- CHECK-NEXT: Identifier@44..46 u1
-- CHECK-NEXT: Comma@46..47 ,
-- CHECK-NEXT: SimpleName@48..50
-- CHECK-NEXT: Identifier@48..50 u2
-- CHECK-NEXT: Colon@51..52 :
-- CHECK-NEXT: SimpleName@53..57
-- CHECK-NEXT: Identifier@53..57 leaf
-- CHECK-NEXT: BindingIndication@58..89
-- CHECK-NEXT: Use@58..61 use
-- CHECK-NEXT: EntityAspect@62..89
-- CHECK-NEXT: Configuration@62..75 configuration
-- CHECK-NEXT: SelectedName@76..89
-- CHECK-NEXT: SimpleName@76..80
-- CHECK-NEXT: Identifier@76..80 work
-- CHECK-NEXT: Dot@80..81 .
-- CHECK-NEXT: Identifier@81..89 leaf_cfg
-- CHECK-NEXT: Semicolon@89..90 ;
-- CHECK-NEXT: End@91..94 end
-- CHECK-NEXT: For@95..98 for
-- CHECK-NEXT: Semicolon@98..99 ;
-- CHECK-NEXT: End@102..105 end
-- CHECK-NEXT: For@106..109 for
-- CHECK-NEXT: Semicolon@109..110 ;
