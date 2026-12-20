entity e is end;
architecture a of e is
  signal s : bit;
begin
  b: block
    port map (p => s);
  begin
  end block b;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BlockStatement@66..120
-- CHECK-NEXT: Label@66..68
-- CHECK-NEXT: DefiningName@66..67
-- CHECK-NEXT: Identifier@66..67 b
-- CHECK-NEXT: Colon@67..68 :
-- CHECK-NEXT: Block@69..74 block
-- CHECK-NEXT: BlockHeader@79..97
-- CHECK-NEXT: PortMapAspect@79..96
-- CHECK-NEXT: Port@79..83 port
-- CHECK-NEXT: Map@84..87 map
-- CHECK-NEXT: AssociationList@88..96
-- CHECK-NEXT: LeftParen@88..89 (
-- CHECK-NEXT: AssociationElement@89..95
-- CHECK-NEXT: Formal@89..90
-- CHECK-NEXT: SimpleName@89..90
-- CHECK-NEXT: Identifier@89..90 p
-- CHECK-NEXT: Arrow@91..93 =>
-- CHECK-NEXT: SimpleName@94..95
-- CHECK-NEXT: Identifier@94..95 s
-- CHECK-NEXT: RightParen@95..96 )
-- CHECK-NEXT: Semicolon@96..97 ;
-- CHECK-NEXT: DeclarativePart@100..100
-- CHECK-NEXT: Begin@100..105 begin
-- CHECK-NEXT: ConcurrentStatements@108..108
-- CHECK-NEXT: End@108..111 end
-- CHECK-NEXT: Block@112..117 block
-- CHECK-NEXT: ClosingName@118..119
-- CHECK-NEXT: Identifier@118..119 b
-- CHECK-NEXT: Semicolon@119..120 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:79..83: error[DT0101]: a port map requires a port clause before it
-- CHECK-NOT: error[
