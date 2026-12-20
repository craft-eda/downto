architecture a of e is
begin
  adder port map (x, y, z);
  entity work.leaf;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..76
-- CHECK-NEXT: ComponentInstantiation@31..56
-- CHECK-NEXT: InstantiatedUnit@31..36
-- CHECK-NEXT: SimpleName@31..36
-- CHECK-NEXT: Identifier@31..36 adder
-- CHECK-NEXT: PortMapAspect@37..55
-- CHECK-NEXT: Port@37..41 port
-- CHECK-NEXT: Map@42..45 map
-- CHECK-NEXT: AssociationList@46..55
-- CHECK-NEXT: LeftParen@46..47 (
-- CHECK-NEXT: AssociationElement@47..48
-- CHECK-NEXT: SimpleName@47..48
-- CHECK-NEXT: Identifier@47..48 x
-- CHECK-NEXT: Comma@48..49 ,
-- CHECK-NEXT: AssociationElement@50..51
-- CHECK-NEXT: SimpleName@50..51
-- CHECK-NEXT: Identifier@50..51 y
-- CHECK-NEXT: Comma@51..52 ,
-- CHECK-NEXT: AssociationElement@53..54
-- CHECK-NEXT: SimpleName@53..54
-- CHECK-NEXT: Identifier@53..54 z
-- CHECK-NEXT: RightParen@54..55 )
-- CHECK-NEXT: Semicolon@55..56 ;
-- CHECK-NEXT: ComponentInstantiation@59..76
-- CHECK-NEXT: InstantiatedUnit@59..75
-- CHECK-NEXT: Entity@59..65 entity
-- CHECK-NEXT: SelectedName@66..75
-- CHECK-NEXT: SimpleName@66..70
-- CHECK-NEXT: Identifier@66..70 work
-- CHECK-NEXT: Dot@70..71 .
-- CHECK-NEXT: Identifier@71..75 leaf
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..36: error[DT0101]: this statement requires a label
-- CHECK: input.vhd:59..65: error[DT0101]: this statement requires a label
-- CHECK-NOT: error[
