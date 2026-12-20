entity e is
  port (a : in bit 3; b : out bit);
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: InterfaceList@19..46
-- CHECK-NEXT: LeftParen@19..20 (
-- CHECK-NEXT: InterfaceObjectDeclaration@20..30
-- CHECK-NEXT: IdentifierList@20..21
-- CHECK: Colon@22..23 :
-- CHECK-NEXT: In@24..26 in
-- CHECK-NEXT: SubtypeIndication@27..30
-- CHECK: Error@31..32
-- CHECK-NEXT: DecimalLiteral@31..32 3
-- CHECK-NEXT: Semicolon@32..33 ;
-- CHECK-NEXT: InterfaceObjectDeclaration@34..45
-- CHECK-NEXT: IdentifierList@34..35
-- CHECK: Colon@36..37 :
-- CHECK-NEXT: Out@38..41 out
-- CHECK-NEXT: SubtypeIndication@42..45
-- CHECK: RightParen@45..46 )
-- CHECK: input.vhd:31..31: error[DT0101]: expected ';' or ')'
-- CHECK-NOT: error[
