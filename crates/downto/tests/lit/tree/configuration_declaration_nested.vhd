configuration cfg of top is
  use work.all;
  for rtl
    for u1 : comp use entity work.leaf(rtl); end for;
    for g(0)
      for all : comp use open; end for;
    end for;
  end for;
end configuration cfg;
entity e is end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConfigurationDeclaration@0..207
-- CHECK: DefiningName@14..17
-- CHECK: SimpleName@21..24
-- CHECK: DeclarativePart@30..43
-- CHECK: UseClause@30..43
-- CHECK: SelectedName@34..42
-- CHECK: SimpleName@34..38
-- CHECK: BlockConfiguration@46..184
-- CHECK: BlockSpecification@50..53
-- CHECK: SimpleName@50..53
-- CHECK: ComponentConfiguration@58..107
-- CHECK: ComponentSpecification@62..71
-- CHECK: InstantiationList@62..64
-- CHECK: SimpleName@62..64
-- CHECK: SimpleName@67..71
-- CHECK: BindingIndication@72..97
-- CHECK: EntityAspect@76..97
-- CHECK: SelectedName@83..92
-- CHECK: SimpleName@83..87
-- CHECK: SimpleName@93..96
-- CHECK: BlockConfiguration@112..173
-- CHECK: BlockSpecification@116..120
-- CHECK: SimpleName@116..117
-- CHECK: Literal@118..119
-- CHECK: ComponentConfiguration@127..160
-- CHECK: ComponentSpecification@131..141
-- CHECK: InstantiationList@131..134
-- CHECK: SimpleName@137..141
-- CHECK: BindingIndication@142..150
-- CHECK: EntityAspect@146..150
-- CHECK: ClosingName@203..206
