entity e is end;
architecture a of e is
begin
  b: block
    generic map (g => 1);
  begin
  end block b;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: BlockStatement@48..105
-- CHECK-NEXT: Label@48..50
-- CHECK-NEXT: DefiningName@48..49
-- CHECK-NEXT: Identifier@48..49 b
-- CHECK-NEXT: Colon@49..50 :
-- CHECK-NEXT: Block@51..56 block
-- CHECK-NEXT: BlockHeader@61..82
-- CHECK-NEXT: GenericMapAspect@61..81
-- CHECK-NEXT: Generic@61..68 generic
-- CHECK-NEXT: Map@69..72 map
-- CHECK-NEXT: AssociationList@73..81
-- CHECK-NEXT: LeftParen@73..74 (
-- CHECK-NEXT: AssociationElement@74..80
-- CHECK-NEXT: Formal@74..75
-- CHECK-NEXT: SimpleName@74..75
-- CHECK-NEXT: Identifier@74..75 g
-- CHECK-NEXT: Arrow@76..78 =>
-- CHECK-NEXT: Literal@79..80
-- CHECK-NEXT: DecimalLiteral@79..80 1
-- CHECK-NEXT: RightParen@80..81 )
-- CHECK-NEXT: Semicolon@81..82 ;
-- CHECK-NEXT: DeclarativePart@85..85
-- CHECK-NEXT: Begin@85..90 begin
-- CHECK-NEXT: ConcurrentStatements@93..93
-- CHECK-NEXT: End@93..96 end
-- CHECK-NEXT: Block@97..102 block
-- CHECK-NEXT: ClosingName@103..104
-- CHECK-NEXT: Identifier@103..104 b
-- CHECK-NEXT: Semicolon@104..105 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:61..68: error[DT0101]: a generic map requires a generic clause before it
-- CHECK-NOT: error[
