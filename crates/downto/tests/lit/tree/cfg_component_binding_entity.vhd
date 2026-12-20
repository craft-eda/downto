configuration c of top is
  for rtl
    for u1 : adder
      use entity work.adder(fast);
    end for;
  end for;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: BlockConfiguration@28..113
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: ComponentConfiguration@40..102
-- CHECK-NEXT: For@40..43 for
-- CHECK-NEXT: ComponentSpecification@44..54
-- CHECK-NEXT: InstantiationList@44..46
-- CHECK-NEXT: SimpleName@44..46
-- CHECK-NEXT: Identifier@44..46 u1
-- CHECK-NEXT: Colon@47..48 :
-- CHECK-NEXT: SimpleName@49..54
-- CHECK-NEXT: Identifier@49..54 adder
-- CHECK-NEXT: BindingIndication@61..88
-- CHECK-NEXT: Use@61..64 use
-- CHECK-NEXT: EntityAspect@65..88
-- CHECK-NEXT: Entity@65..71 entity
-- CHECK-NEXT: SelectedName@72..82
-- CHECK-NEXT: SimpleName@72..76
-- CHECK-NEXT: Identifier@72..76 work
-- CHECK-NEXT: Dot@76..77 .
-- CHECK-NEXT: Identifier@77..82 adder
-- CHECK-NEXT: LeftParen@82..83 (
-- CHECK-NEXT: SimpleName@83..87
-- CHECK-NEXT: Identifier@83..87 fast
-- CHECK-NEXT: RightParen@87..88 )
-- CHECK-NEXT: Semicolon@88..89 ;
-- CHECK-NEXT: End@94..97 end
-- CHECK-NEXT: For@98..101 for
-- CHECK-NEXT: Semicolon@101..102 ;
-- CHECK-NEXT: End@105..108 end
-- CHECK-NEXT: For@109..112 for
-- CHECK-NEXT: Semicolon@112..113 ;
