architecture a of e is
begin
  u1: postponed adder port map (x);
  u2: postponed entity work.leaf;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@31..98
-- CHECK-NEXT: ComponentInstantiation@31..64
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 u1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: Postponed@35..44 postponed
-- CHECK-NEXT: InstantiatedUnit@45..50
-- CHECK-NEXT: SimpleName@45..50
-- CHECK-NEXT: Identifier@45..50 adder
-- CHECK-NEXT: PortMapAspect@51..63
-- CHECK-NEXT: Port@51..55 port
-- CHECK-NEXT: Map@56..59 map
-- CHECK-NEXT: AssociationList@60..63
-- CHECK-NEXT: LeftParen@60..61 (
-- CHECK-NEXT: AssociationElement@61..62
-- CHECK-NEXT: SimpleName@61..62
-- CHECK-NEXT: Identifier@61..62 x
-- CHECK-NEXT: RightParen@62..63 )
-- CHECK-NEXT: Semicolon@63..64 ;
-- CHECK-NEXT: ComponentInstantiation@67..98
-- CHECK-NEXT: Label@67..70
-- CHECK-NEXT: DefiningName@67..69
-- CHECK-NEXT: Identifier@67..69 u2
-- CHECK-NEXT: Colon@69..70 :
-- CHECK-NEXT: Postponed@71..80 postponed
-- CHECK-NEXT: InstantiatedUnit@81..97
-- CHECK-NEXT: Entity@81..87 entity
-- CHECK-NEXT: SelectedName@88..97
-- CHECK-NEXT: SimpleName@88..92
-- CHECK-NEXT: Identifier@88..92 work
-- CHECK-NEXT: Dot@92..93 .
-- CHECK-NEXT: Identifier@93..97 leaf
-- CHECK-NEXT: Semicolon@97..98 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:35..44: error[DT0101]: this statement cannot be postponed
-- CHECK: input.vhd:71..80: error[DT0101]: this statement cannot be postponed
-- CHECK-NOT: error[
