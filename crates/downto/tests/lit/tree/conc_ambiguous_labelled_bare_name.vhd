architecture a of e is
begin
  u1: widget;
  u2: work.pkg.flush;
end;
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ConcurrentStatements@31..64
-- CHECK-NEXT: AmbiguousInstantiationOrCall@31..42
-- CHECK-NEXT: Label@31..34
-- CHECK-NEXT: DefiningName@31..33
-- CHECK-NEXT: Identifier@31..33 u1
-- CHECK-NEXT: Colon@33..34 :
-- CHECK-NEXT: SimpleName@35..41
-- CHECK-NEXT: Identifier@35..41 widget
-- CHECK-NEXT: Semicolon@41..42 ;
-- CHECK-NEXT: AmbiguousInstantiationOrCall@45..64
-- CHECK-NEXT: Label@45..48
-- CHECK-NEXT: DefiningName@45..47
-- CHECK-NEXT: Identifier@45..47 u2
-- CHECK-NEXT: Colon@47..48 :
-- CHECK-NEXT: SelectedName@49..63
-- CHECK-NEXT: SelectedName@49..57
-- CHECK-NEXT: SimpleName@49..53
-- CHECK-NEXT: Identifier@49..53 work
-- CHECK-NEXT: Dot@53..54 .
-- CHECK-NEXT: Identifier@54..57 pkg
-- CHECK-NEXT: Dot@57..58 .
-- CHECK-NEXT: Identifier@58..63 flush
-- CHECK-NEXT: Semicolon@63..64 ;
