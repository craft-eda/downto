architecture rtl of e is
  property p is always a;
  signal s : bit;
begin end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: PslDeclaration@27..50
-- CHECK-NEXT: Property@27..35 property
-- CHECK-NEXT: Identifier@36..37 p
-- CHECK-NEXT: Is@38..40 is
-- CHECK-NEXT: Identifier@41..47 always
-- CHECK-NEXT: Identifier@48..49 a
-- CHECK-NEXT: Semicolon@49..50 ;
-- CHECK: SignalDeclaration@53..68
-- CHECK: input.vhd:27..35: error[DT0108]: PSL declarations are not supported yet
-- CHECK-NOT: error[
