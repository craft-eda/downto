architecture a of e is
begin
  u1: entity work.counter port map (clk, open);
  u2: entity counter;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..98
-- CHECK-NEXT: ComponentInstantiation@31..76
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 u1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: InstantiatedUnit@35..54
-- CHECK-NEXT: Entity@35..41 entity
-- CHECK-NEXT: SelectedName@42..54
-- CHECK-NEXT: SimpleName@42..46
-- CHECK-NEXT: Identifier@42..46 work
-- CHECK-NEXT: Dot@46..47 .
-- CHECK-NEXT: Identifier@47..54 counter
-- CHECK-NEXT: PortMapAspect@55..75
-- CHECK-NEXT: Port@55..59 port
-- CHECK-NEXT: Map@60..63 map
-- CHECK-NEXT: AssociationList@64..75
-- CHECK-NEXT: LeftParen@64..65 (
-- CHECK-NEXT: AssociationElement@65..68
-- CHECK-NEXT: SimpleName@65..68
-- CHECK-NEXT: Identifier@65..68 clk
-- CHECK-NEXT: Comma@68..69 ,
-- CHECK-NEXT: AssociationElement@70..74
-- CHECK-NEXT: Open@70..74 open
-- CHECK-NEXT: RightParen@74..75 )
-- CHECK-NEXT: Semicolon@75..76 ;
-- CHECK-NEXT: ComponentInstantiation@79..98
-- CHECK-NEXT: Label@79..82
-- CHECK-NEXT: DefiningName@79..81
-- CHECK-NEXT: Identifier@79..81 u2
-- CHECK-NEXT: Colon@81..82 :
-- CHECK-NEXT: InstantiatedUnit@83..97
-- CHECK-NEXT: Entity@83..89 entity
-- CHECK-NEXT: SimpleName@90..97
-- CHECK-NEXT: Identifier@90..97 counter
-- CHECK-NEXT: Semicolon@97..98 ;
