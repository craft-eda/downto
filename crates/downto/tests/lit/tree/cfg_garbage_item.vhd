configuration c of top is
  for rtl
    signal x : bit;
    for u1 : cell use open; end for;
  end for;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BlockConfiguration@28..103
-- CHECK-NEXT: For@28..31 for
-- CHECK-NEXT: BlockSpecification@32..35
-- CHECK-NEXT: SimpleName@32..35
-- CHECK-NEXT: Identifier@32..35 rtl
-- CHECK-NEXT: Error@40..55
-- CHECK-NEXT: Signal@40..46 signal
-- CHECK-NEXT: Identifier@47..48 x
-- CHECK-NEXT: Colon@49..50 :
-- CHECK-NEXT: Identifier@51..54 bit
-- CHECK-NEXT: Semicolon@54..55 ;
-- CHECK-NEXT: ComponentConfiguration@60..92
-- CHECK-NEXT: For@60..63 for
-- CHECK-NEXT: ComponentSpecification@64..73
-- CHECK-NEXT: InstantiationList@64..66
-- CHECK-NEXT: SimpleName@64..66
-- CHECK-NEXT: Identifier@64..66 u1
-- CHECK-NEXT: Colon@67..68 :
-- CHECK-NEXT: SimpleName@69..73
-- CHECK-NEXT: Identifier@69..73 cell
-- CHECK-NEXT: BindingIndication@74..82
-- CHECK-NEXT: Use@74..77 use
-- CHECK-NEXT: EntityAspect@78..82
-- CHECK-NEXT: Open@78..82 open
-- CHECK-NEXT: Semicolon@82..83 ;
-- CHECK-NEXT: End@84..87 end
-- CHECK-NEXT: For@88..91 for
-- CHECK-NEXT: Semicolon@91..92 ;
-- CHECK-NEXT: End@95..98 end
-- CHECK-NEXT: For@99..102 for
-- CHECK-NEXT: Semicolon@102..103 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:40..46: error[DT0101]: expected 'for' or 'end'
-- CHECK-NOT: error[
