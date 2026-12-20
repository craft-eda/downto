configuration c of top is
  for rtl
    for all : spare use open; end for;
    for others : leaf use entity work.leaf; end for;
  end for;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockConfiguration@28..138
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: ComponentConfiguration@40..74
-- CHECK-NEXT: For@40..43 for
-- CHECK-NEXT: ComponentSpecification@44..55
-- CHECK-NEXT: InstantiationList@44..47
-- CHECK-NEXT: All@44..47 all
-- CHECK-NEXT: Colon@48..49 :
-- CHECK-NEXT: SimpleName@50..55
-- CHECK-NEXT: Identifier@50..55 spare
-- CHECK-NEXT: BindingIndication@56..64
-- CHECK-NEXT: Use@56..59 use
-- CHECK-NEXT: EntityAspect@60..64
-- CHECK-NEXT: Open@60..64 open
-- CHECK-NEXT: Semicolon@64..65 ;
-- CHECK-NEXT: End@66..69 end
-- CHECK-NEXT: For@70..73 for
-- CHECK-NEXT: Semicolon@73..74 ;
-- CHECK-NEXT: ComponentConfiguration@79..127
-- CHECK-NEXT: For@79..82 for
-- CHECK-NEXT: ComponentSpecification@83..96
-- CHECK-NEXT: InstantiationList@83..89
-- CHECK-NEXT: Others@83..89 others
-- CHECK-NEXT: Colon@90..91 :
-- CHECK-NEXT: SimpleName@92..96
-- CHECK-NEXT: Identifier@92..96 leaf
-- CHECK-NEXT: BindingIndication@97..117
-- CHECK-NEXT: Use@97..100 use
-- CHECK-NEXT: EntityAspect@101..117
-- CHECK-NEXT: Entity@101..107 entity
-- CHECK-NEXT: SelectedName@108..117
-- CHECK-NEXT: SimpleName@108..112
-- CHECK-NEXT: Identifier@108..112 work
-- CHECK-NEXT: Dot@112..113 .
-- CHECK-NEXT: Identifier@113..117 leaf
-- CHECK-NEXT: Semicolon@117..118 ;
-- CHECK-NEXT: End@119..122 end
-- CHECK-NEXT: For@123..126 for
-- CHECK-NEXT: Semicolon@126..127 ;
-- CHECK-NEXT: End@130..133 end
-- CHECK-NEXT: For@134..137 for
-- CHECK-NEXT: Semicolon@137..138 ;
