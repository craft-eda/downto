architecture a of e is
begin
  u1: configuration work.counter_cfg port map (clk => clk);
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..88
-- CHECK-NEXT: ComponentInstantiation@31..88
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 u1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: InstantiatedUnit@35..65
-- CHECK-NEXT: Configuration@35..48 configuration
-- CHECK-NEXT: SelectedName@49..65
-- CHECK-NEXT: SimpleName@49..53
-- CHECK-NEXT: Identifier@49..53 work
-- CHECK-NEXT: Dot@53..54 .
-- CHECK-NEXT: Identifier@54..65 counter_cfg
-- CHECK-NEXT: PortMapAspect@66..87
-- CHECK-NEXT: Port@66..70 port
-- CHECK-NEXT: Map@71..74 map
-- CHECK-NEXT: AssociationList@75..87
-- CHECK-NEXT: LeftParen@75..76 (
-- CHECK-NEXT: AssociationElement@76..86
-- CHECK-NEXT: Formal@76..79
-- CHECK-NEXT: SimpleName@76..79
-- CHECK-NEXT: Identifier@76..79 clk
-- CHECK-NEXT: Arrow@80..82 =>
-- CHECK-NEXT: SimpleName@83..86
-- CHECK-NEXT: Identifier@83..86 clk
-- CHECK-NEXT: RightParen@86..87 )
-- CHECK-NEXT: Semicolon@87..88 ;
