package body p is
  procedure q is
    signal s : bit;
  begin end;
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: SignalDeclaration@39..54
-- CHECK-NEXT: Signal@39..45 signal
-- CHECK-NEXT: IdentifierList@46..47
-- CHECK: Colon@48..49 :
-- CHECK-NEXT: SubtypeIndication@50..53
-- CHECK: Semicolon@53..54 ;
-- CHECK: input.vhd:39..45: error[DT0107]: declaration is not allowed in this declarative region
-- CHECK-NOT: error[
