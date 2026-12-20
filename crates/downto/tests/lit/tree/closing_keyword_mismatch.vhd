entity e is end architecture;
package p is end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: EntityDeclaration@0..29
-- CHECK-NEXT: Entity@0..6 entity
-- CHECK-NEXT: DefiningName@7..8
-- CHECK: Is@9..11 is
-- CHECK-NEXT: DeclarativePart@12..12
-- CHECK-NEXT: End@12..15 end
-- CHECK-NEXT: Error@16..28
-- CHECK: Semicolon@28..29 ;
-- CHECK: PackageDeclaration@30..47
-- CHECK: input.vhd:16..28: error[DT0101]: closing reserved word does not match the construct
-- CHECK-NOT: error[
