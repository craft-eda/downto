entity e is
  port (a : in bit;
  procedure x;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: EntityDeclaration@0..51
-- CHECK-NEXT: Entity@0..6 entity
-- CHECK-NEXT: DefiningName@7..8
-- CHECK-NEXT: Identifier@7..8 e
-- CHECK-NEXT: Is@9..11 is
-- CHECK-NEXT: PortClause@14..31
-- CHECK-NEXT: Port@14..18 port
-- CHECK-NEXT: InterfaceList@19..31
-- CHECK-NEXT: LeftParen@19..20 (
-- CHECK-NEXT: InterfaceObjectDeclaration@20..30
-- CHECK-NEXT: IdentifierList@20..21
-- CHECK-NEXT: DefiningName@20..21
-- CHECK-NEXT: Identifier@20..21 a
-- CHECK-NEXT: Colon@22..23 :
-- CHECK-NEXT: In@24..26 in
-- CHECK-NEXT: SubtypeIndication@27..30
-- CHECK-NEXT: SimpleName@27..30
-- CHECK-NEXT: Identifier@27..30 bit
-- CHECK-NEXT: Semicolon@30..31 ;
-- CHECK-NEXT: RightParen@31..31 missing
-- CHECK-NEXT: Semicolon@31..31 missing
-- CHECK-NEXT: DeclarativePart@34..46
-- CHECK-NEXT: SubprogramDeclaration@34..46
-- CHECK-NEXT: SubprogramSpecification@34..45
-- CHECK-NEXT: Procedure@34..43 procedure
-- CHECK-NEXT: DefiningName@44..45
-- CHECK-NEXT: Identifier@44..45 x
-- CHECK-NEXT: Semicolon@45..46 ;
-- CHECK-NEXT: End@47..50 end
-- CHECK-NEXT: Semicolon@50..51 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:31..31: error[DT0101]: expected ')'
-- CHECK-NOT: error[
