entity e is end;
architecture a of e is
  signal a, b : bit;
begin
  assert always (a |-> b);
end;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: ConcurrentStatements@69..93
-- CHECK-NEXT: PslDirective@69..93
-- CHECK-NEXT: Assert@69..75 assert
-- CHECK-NEXT: Identifier@76..82 always
-- CHECK-NEXT: LeftParen@83..84 (
-- CHECK-NEXT: Identifier@84..85 a
-- CHECK-NEXT: Bar@86..87 |
-- CHECK-NEXT: Minus@87..88 -
-- CHECK-NEXT: Greater@88..89 >
-- CHECK-NEXT: Identifier@90..91 b
-- CHECK-NEXT: RightParen@91..92 )
-- CHECK-NEXT: Semicolon@92..93 ;
-- CHECK-NOT: error[
-- CHECK: input.vhd:69..75: error[DT0108]: PSL directives are not supported yet
-- CHECK-NOT: error[
